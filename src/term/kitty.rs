use super::ImageSize;
use base64::prelude::*;
use std::io::Write;

pub fn draw_png(buf: &[u8], size: ImageSize) -> Result<(), Box<dyn std::error::Error>> {
    let encoded = BASE64_STANDARD.encode(&buf);
    let mut chunks = encoded.as_bytes().chunks(4096).enumerate().peekable();
    let mut stdout = std::io::stdout().lock();

    while let Some((i, ch)) = chunks.next() {
        let has_more = chunks.peek().is_some() as u32;

        if i == 0 {
            std::write!(
                stdout,
                "\x1b_Ga=T,f=100,c={},r={},m={};",
                size.cols,
                size.rows,
                has_more
            )?;
        } else {
            std::write!(stdout, "\x1b_Gm={};", has_more)?;
        }
        stdout.write_all(ch)?;
        std::write!(stdout, "\x1b\\")?;
    }

    stdout.flush()?;

    Ok(())
}
