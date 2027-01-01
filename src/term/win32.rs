use super::{
    CellSize, WindowSize,
    caps::{ColorLevel, term_supports_ansi},
};
use std::{
    fs::{File, OpenOptions},
    io::{self, IsTerminal},
    os::windows::io::AsRawHandle,
};
use windows::Win32::{
    Foundation::{ERROR_INVALID_PARAMETER, HANDLE, WAIT_FAILED, WAIT_OBJECT_0},
    System::{
        Console::{
            CONSOLE_MODE, CONSOLE_SCREEN_BUFFER_INFO, ENABLE_ECHO_INPUT, ENABLE_LINE_INPUT,
            ENABLE_PROCESSED_INPUT, ENABLE_PROCESSED_OUTPUT, ENABLE_VIRTUAL_TERMINAL_INPUT,
            ENABLE_VIRTUAL_TERMINAL_PROCESSING, GetConsoleMode, GetConsoleScreenBufferInfo,
            INPUT_RECORD, KEY_EVENT, ReadConsoleInputW, SetConsoleMode,
        },
        Threading::WaitForSingleObject,
    },
};

const POLL_INTERVAL_MS: u32 = 100;

struct ModeGuard {
    handle: HANDLE,
    saved: CONSOLE_MODE,
}

impl ModeGuard {
    fn set(handle: HANDLE, saved: CONSOLE_MODE, mode: CONSOLE_MODE) -> windows::core::Result<Self> {
        unsafe { SetConsoleMode(handle, mode)? };
        Ok(Self { handle, saved })
    }
}

impl Drop for ModeGuard {
    fn drop(&mut self) {
        if let Err(e) = unsafe { SetConsoleMode(self.handle, self.saved) } {
            log::error!("could not restore the console mode: {e}");
        }
    }
}

fn console_mode(handle: HANDLE) -> windows::core::Result<CONSOLE_MODE> {
    let mut mode = CONSOLE_MODE::default();
    unsafe { GetConsoleMode(handle, &mut mode)? };
    Ok(mode)
}

fn stdout_handle() -> HANDLE {
    HANDLE(io::stdout().as_raw_handle())
}

pub struct Output {
    vt: Option<ModeGuard>,
    is_msys_pty: bool,
}

impl Output {
    pub fn open() -> io::Result<Self> {
        let handle = stdout_handle();
        let Ok(mode) = console_mode(handle) else {
            return Ok(Self {
                vt: None,
                is_msys_pty: io::stdout().is_terminal(),
            });
        };

        let vt_mode = mode | ENABLE_PROCESSED_OUTPUT | ENABLE_VIRTUAL_TERMINAL_PROCESSING;
        let vt = match ModeGuard::set(handle, mode, vt_mode) {
            Ok(guard) => Some(guard),
            Err(e) if e.code() == ERROR_INVALID_PARAMETER.to_hresult() => None,
            Err(e) => return Err(e.into()),
        };

        Ok(Self {
            vt,
            is_msys_pty: false,
        })
    }

    pub fn supports_ansi(&self) -> bool {
        self.vt.is_some() || (self.is_msys_pty && term_supports_ansi())
    }

    pub fn can_query(&self) -> bool {
        self.vt.is_some()
    }

    pub fn min_colors(&self) -> ColorLevel {
        if self.vt.is_some() {
            ColorLevel::TrueColor
        } else {
            ColorLevel::Ansi16
        }
    }

    pub fn window_size(&self) -> Option<WindowSize> {
        let mut info = CONSOLE_SCREEN_BUFFER_INFO::default();
        unsafe { GetConsoleScreenBufferInfo(stdout_handle(), &mut info).ok()? };

        let window = info.srWindow;
        Some(WindowSize {
            cols: u16::try_from(window.Right - window.Left + 1).ok()?,
            rows: u16::try_from(window.Bottom - window.Top + 1).ok()?,
        })
    }

    pub fn cell_size(&self) -> Option<CellSize> {
        None
    }
}

pub struct RawInput {
    // Declared before `console`, as the handle must still be open when the mode is restored.
    _mode: ModeGuard,
    console: File,
}

impl RawInput {
    pub fn open() -> io::Result<Self> {
        let console = OpenOptions::new().read(true).write(true).open("CONIN$")?;
        let handle = HANDLE(console.as_raw_handle());

        let saved = console_mode(handle)?;
        let raw = (saved & !(ENABLE_LINE_INPUT | ENABLE_ECHO_INPUT | ENABLE_PROCESSED_INPUT))
            | ENABLE_VIRTUAL_TERMINAL_INPUT;

        Ok(Self {
            _mode: ModeGuard::set(handle, saved, raw)?,
            console,
        })
    }

    pub fn poll(&mut self, received: &mut Vec<u8>) -> io::Result<()> {
        let handle = HANDLE(self.console.as_raw_handle());

        match unsafe { WaitForSingleObject(handle, POLL_INTERVAL_MS) } {
            WAIT_OBJECT_0 => {}
            WAIT_FAILED => return Err(io::Error::last_os_error()),
            _ => return Ok(()),
        }

        // Read events rather than characters: the handle is also signaled by e.g. focus changes,
        // on which a character read would block.
        let mut events = [INPUT_RECORD::default(); 128];
        let mut len = 0;
        unsafe { ReadConsoleInputW(handle, &mut events, &mut len)? };

        for event in &events[..len as usize] {
            if u32::from(event.EventType) != KEY_EVENT {
                continue;
            }
            let (key, unit) = unsafe {
                let key = event.Event.KeyEvent;
                (key, key.uChar.UnicodeChar)
            };
            if let (true, Ok(byte @ 1..=0x7f)) = (key.bKeyDown.as_bool(), u8::try_from(unit)) {
                received.push(byte);
            }
        }

        Ok(())
    }
}
