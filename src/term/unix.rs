use super::{
    CellSize, WindowSize,
    caps::{ColorLevel, term_supports_ansi},
};
use std::{
    fs::File,
    io::{self, IsTerminal, Read},
    mem::MaybeUninit,
    os::fd::AsRawFd,
};

pub struct Output {
    is_terminal: bool,
}

impl Output {
    pub fn open() -> io::Result<Self> {
        Ok(Self {
            is_terminal: io::stdout().is_terminal(),
        })
    }

    pub fn supports_ansi(&self) -> bool {
        self.is_terminal && term_supports_ansi()
    }

    pub fn can_query(&self) -> bool {
        self.supports_ansi()
    }

    pub fn min_colors(&self) -> ColorLevel {
        ColorLevel::Ansi16
    }

    pub fn window_size(&self) -> Option<WindowSize> {
        let size = self.winsize()?;
        (size.ws_col > 0 && size.ws_row > 0).then_some(WindowSize {
            cols: size.ws_col,
            rows: size.ws_row,
        })
    }

    pub fn cell_size(&self) -> Option<CellSize> {
        let size = self.winsize()?;
        CellSize::new(
            size.ws_xpixel.checked_div(size.ws_col)?,
            size.ws_ypixel.checked_div(size.ws_row)?,
        )
    }

    fn winsize(&self) -> Option<libc::winsize> {
        let mut size = MaybeUninit::<libc::winsize>::uninit();
        unsafe {
            (libc::ioctl(libc::STDOUT_FILENO, libc::TIOCGWINSZ, size.as_mut_ptr()) == 0)
                .then(|| size.assume_init())
        }
    }
}

pub struct RawInput {
    tty: File,
    saved: libc::termios,
}

impl RawInput {
    pub fn open() -> io::Result<Self> {
        let tty = File::open("/dev/tty")?;
        let fd = tty.as_raw_fd();

        // Changing the mode from a background job would get the whole process stopped.
        if unsafe { libc::tcgetpgrp(fd) != libc::getpgrp() } {
            return Err(io::Error::other("not running in the foreground"));
        }

        let mut saved = MaybeUninit::<libc::termios>::uninit();
        let saved = unsafe {
            if libc::tcgetattr(fd, saved.as_mut_ptr()) != 0 {
                return Err(io::Error::last_os_error());
            }
            saved.assume_init()
        };

        let mut raw = saved;
        raw.c_lflag &= !(libc::ICANON | libc::ECHO | libc::ISIG);
        // Let `read` return empty-handed after 100 ms. Unlike `poll`, this works with /dev/tty
        // on macOS too.
        raw.c_cc[libc::VMIN] = 0;
        raw.c_cc[libc::VTIME] = 1;

        if unsafe { libc::tcsetattr(fd, libc::TCSANOW, &raw) } != 0 {
            return Err(io::Error::last_os_error());
        }

        Ok(Self { tty, saved })
    }

    pub fn poll(&mut self, received: &mut Vec<u8>) -> io::Result<()> {
        let mut buf = [0; 256];
        match self.tty.read(&mut buf) {
            Ok(len) => received.extend_from_slice(&buf[..len]),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
        Ok(())
    }
}

impl Drop for RawInput {
    fn drop(&mut self) {
        if unsafe { libc::tcsetattr(self.tty.as_raw_fd(), libc::TCSANOW, &self.saved) } != 0 {
            let e = io::Error::last_os_error();
            log::error!("could not restore the terminal mode: {e}");
        }
    }
}
