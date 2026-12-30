#[cfg(target_os = "windows")]
mod win32;

#[cfg(target_os = "windows")]
use win32::RawTerminal;

pub struct Term {
    pub cols: u16,
    pub rows: u16,
    raw: RawTerminal,
}

impl Term {
    pub fn open() -> Result<Self, Box<dyn std::error::Error>> {
        let raw = RawTerminal::open()?;
        Ok(Term {
            cols: 0,
            rows: 0,
            raw,
        })
    }
}
