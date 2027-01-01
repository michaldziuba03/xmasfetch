pub mod ansi;
mod caps;
mod image_size;
pub mod kitty;
mod query;
pub mod sixel;

#[cfg(target_family = "unix")]
#[path = "unix.rs"]
mod sys;

#[cfg(target_os = "windows")]
#[path = "win32.rs"]
mod sys;

pub use caps::{Capabilities, ImageProtocol};
pub use image_size::ImageSize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellSize {
    pub width: u16,
    pub height: u16,
}

impl CellSize {
    fn new(width: u16, height: u16) -> Option<Self> {
        (width > 0 && height > 0).then_some(Self { width, height })
    }
}

impl Default for CellSize {
    fn default() -> Self {
        Self {
            width: 10,
            height: 20,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindowSize {
    pub cols: u16,
    pub rows: u16,
}

pub struct Term {
    output: sys::Output,
}

impl Term {
    pub fn open() -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            output: sys::Output::open()?,
        })
    }

    pub fn capabilities(&self) -> Capabilities {
        Capabilities::detect(&self.output)
    }
}
