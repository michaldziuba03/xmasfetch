use super::{CellSize, sys::RawInput};
use std::{
    env,
    io::{self, Write},
    time::{Duration, Instant},
};

const TIMEOUT: Duration = Duration::from_secs(1);

const KITTY_GRAPHICS: &str = "\x1b_Gi=31,s=1,v=1,a=q,t=d,f=24;AAAA\x1b\\";
const CELL_SIZE: &str = "\x1b[16t";
// Has to be sent last: practically every terminal answers it, and answers come in order, so this
// reply means that there is nothing more to wait for.
const DEVICE_ATTRIBUTES: &str = "\x1b[c";

const DA1_SIXEL: &[u8] = b"4";

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Replies {
    pub kitty: bool,
    pub sixel: bool,
    pub cell_size: Option<CellSize>,
    complete: bool,
}

pub fn run() -> io::Result<Replies> {
    let mut input = RawInput::open()?;

    let mut stdout = io::stdout().lock();
    // Terminal.app prints the contents of APC sequences instead of ignoring them.
    if env::var_os("TERM_PROGRAM").is_none_or(|v| v != "Apple_Terminal") {
        stdout.write_all(KITTY_GRAPHICS.as_bytes())?;
    }
    stdout.write_all(CELL_SIZE.as_bytes())?;
    stdout.write_all(DEVICE_ATTRIBUTES.as_bytes())?;
    stdout.flush()?;

    let deadline = Instant::now() + TIMEOUT;
    let mut received = Vec::new();
    loop {
        input.poll(&mut received)?;
        let replies = Replies::parse(&received);
        if replies.complete {
            return Ok(replies);
        }
        if Instant::now() >= deadline {
            log::warn!("the terminal did not answer within {TIMEOUT:?}");
            return Ok(replies);
        }
    }
}

impl Replies {
    fn parse(mut input: &[u8]) -> Self {
        let mut replies = Self::default();

        while let Some(esc) = input.iter().position(|&b| b == 0x1b) {
            input = &input[esc + 1..];

            if let Some(body) = input.strip_prefix(b"[") {
                let Some(end) = body.iter().position(|b| (0x40..=0x7e).contains(b)) else {
                    break;
                };
                replies.apply_csi(&body[..end], body[end]);
                input = &body[end + 1..];
            } else if let Some(body) = input.strip_prefix(b"_") {
                let Some(end) = body.windows(2).position(|w| w == b"\x1b\\") else {
                    break;
                };
                replies.kitty |= body.starts_with(b"Gi=31") && body[..end].ends_with(b";OK");
                input = &body[end + 2..];
            }
        }

        replies
    }

    fn apply_csi(&mut self, params: &[u8], command: u8) {
        match command {
            b'c' => {
                if let Some(attributes) = params.strip_prefix(b"?") {
                    self.complete = true;
                    self.sixel = attributes
                        .split(|&b| b == b';')
                        .skip(1)
                        .any(|attribute| attribute == DA1_SIXEL);
                }
            }
            b't' => {
                if let Some(size) = parse_cell_size(params) {
                    self.cell_size = Some(size);
                }
            }
            _ => {}
        }
    }
}

fn parse_cell_size(params: &[u8]) -> Option<CellSize> {
    let (height, width) = std::str::from_utf8(params)
        .ok()?
        .strip_prefix("6;")?
        .split_once(';')?;
    CellSize::new(width.parse().ok()?, height.parse().ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_all_replies() {
        let replies = Replies::parse(b"\x1b_Gi=31;OK\x1b\\\x1b[6;20;10t\x1b[?62;4;22c");
        assert_eq!(
            replies,
            Replies {
                kitty: true,
                sixel: true,
                cell_size: CellSize::new(10, 20),
                complete: true,
            }
        );
    }

    #[test]
    fn does_not_mistake_other_attributes_for_sixel() {
        for input in [&b"\x1b[?4c"[..], b"\x1b[?1;2c", b"\x1b[?64;14;42;44c"] {
            let replies = Replies::parse(input);
            assert!(replies.complete);
            assert!(!replies.sixel);
        }
    }

    #[test]
    fn rejects_kitty_error() {
        assert!(!Replies::parse(b"\x1b_Gi=31;ENOTSUPPORTED:no\x1b\\").kitty);
    }

    #[test]
    fn ignores_unknown_cell_size() {
        assert_eq!(Replies::parse(b"\x1b[6;0;0t").cell_size, None);
        assert_eq!(Replies::parse(b"\x1b[4;600;800t").cell_size, None);
    }

    #[test]
    fn skips_key_presses() {
        let replies = Replies::parse(b"ls\x1b[A\x1bx\x1b\x1b[?62;4cq\x1b");
        assert!(replies.complete);
        assert!(replies.sixel);
    }

    #[test]
    fn is_incomplete_until_the_last_byte() {
        let input = b"\x1b_Gi=31;OK\x1b\\\x1b[6;20;10t\x1b[?62;4c";
        for len in 0..input.len() {
            assert!(!Replies::parse(&input[..len]).complete);
        }
        assert!(Replies::parse(input).complete);
    }
}
