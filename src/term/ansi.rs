use super::caps::ColorLevel;

const RED: &str = "\x1b[31m";
const GREEN: &str = "\x1b[32m";
const RESET: &str = "\x1b[0m";

pub struct Palette {
    pub red: &'static str,
    pub green: &'static str,
    pub reset: &'static str,
}

impl Palette {
    pub fn new(colors: ColorLevel) -> Self {
        if colors == ColorLevel::None {
            return Self {
                red: "",
                green: "",
                reset: "",
            };
        }

        Self {
            red: RED,
            green: GREEN,
            reset: RESET,
        }
    }
}
