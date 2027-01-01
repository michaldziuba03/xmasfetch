pub use super::caps::ColorLevel;
use std::ops::RangeInclusive;

const RED: &str = "\x1b[31m";
const GREEN: &str = "\x1b[32m";
const BOLD: &str = "\x1b[1m";
const RESET: &str = "\x1b[0m";

const NORMAL_BACKGROUNDS: RangeInclusive<u8> = 40..=47;
const BRIGHT_BACKGROUNDS: RangeInclusive<u8> = 100..=107;

pub struct Palette {
    pub red: &'static str,
    pub green: &'static str,
    pub bold: &'static str,
    pub reset: &'static str,
}

impl Palette {
    pub fn new(colors: ColorLevel) -> Self {
        if colors == ColorLevel::None {
            return Self {
                red: "",
                green: "",
                bold: "",
                reset: "",
            };
        }

        Self {
            red: RED,
            green: GREEN,
            bold: BOLD,
            reset: RESET,
        }
    }

    pub fn color_blocks(&self) -> Vec<String> {
        if self.reset.is_empty() {
            return Vec::new();
        }

        [NORMAL_BACKGROUNDS, BRIGHT_BACKGROUNDS]
            .into_iter()
            .map(|codes| {
                let blocks: String = codes.map(|code| format!("\x1b[{code}m   ")).collect();
                blocks + self.reset
            })
            .collect()
    }
}
