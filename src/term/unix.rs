#[derive(Default)]
pub struct RawTerminal {}

impl RawTerminal {
    pub fn open() -> Result<Self, Box<dyn std::error::Error>> {
        let mut raw_term = RawTerminal::default();
        Ok(raw_term)
    }
}
