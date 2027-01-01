use super::{CellSize, WindowSize, query, sys};
use std::env;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum ColorLevel {
    #[default]
    None,
    Ansi16,
    Ansi256,
    TrueColor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageProtocol {
    Kitty,
    Sixel,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(dead_code)]
pub struct Capabilities {
    pub ansi: bool,
    pub colors: ColorLevel,
    pub kitty: bool,
    pub sixel: bool,
    pub cell_size: CellSize,
    pub window_size: Option<WindowSize>,
}

impl Capabilities {
    pub(super) fn detect(output: &sys::Output) -> Self {
        if !output.supports_ansi() {
            return Self {
                window_size: output.window_size(),
                ..Self::default()
            };
        }

        let replies = if output.can_query() {
            query::run()
                .inspect_err(|e| log::warn!("could not query the terminal: {e}"))
                .unwrap_or_default()
        } else {
            query::Replies::default()
        };

        let colors = if env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty()) {
            ColorLevel::None
        } else if replies.kitty {
            ColorLevel::TrueColor
        } else {
            output
                .min_colors()
                .max(colors_from_env(&env_str("TERM"), &env_str("COLORTERM")))
        };

        Self {
            ansi: true,
            colors,
            kitty: replies.kitty,
            sixel: replies.sixel,
            cell_size: replies
                .cell_size
                .or_else(|| output.cell_size())
                .unwrap_or_default(),
            window_size: output.window_size(),
        }
    }

    pub fn image_protocol(&self) -> Option<ImageProtocol> {
        if self.kitty {
            Some(ImageProtocol::Kitty)
        } else if self.sixel {
            Some(ImageProtocol::Sixel)
        } else {
            None
        }
    }
}

pub(super) fn term_supports_ansi() -> bool {
    let term = env_str("TERM");
    !term.is_empty() && term != "dumb"
}

fn env_str(name: &str) -> String {
    env::var(name).unwrap_or_default()
}

fn colors_from_env(term: &str, colorterm: &str) -> ColorLevel {
    if matches!(colorterm, "truecolor" | "24bit") || term.ends_with("-direct") {
        ColorLevel::TrueColor
    } else if term.contains("256color") {
        ColorLevel::Ansi256
    } else {
        ColorLevel::Ansi16
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_colors_from_env() {
        assert_eq!(
            colors_from_env("xterm-256color", "truecolor"),
            ColorLevel::TrueColor
        );
        assert_eq!(colors_from_env("xterm-direct", ""), ColorLevel::TrueColor);
        assert_eq!(colors_from_env("tmux-256color", ""), ColorLevel::Ansi256);
        assert_eq!(colors_from_env("linux", ""), ColorLevel::Ansi16);
    }

    #[test]
    fn prefers_kitty_over_sixel() {
        let mut caps = Capabilities {
            kitty: true,
            sixel: true,
            ..Default::default()
        };
        assert_eq!(caps.image_protocol(), Some(ImageProtocol::Kitty));
        caps.kitty = false;
        assert_eq!(caps.image_protocol(), Some(ImageProtocol::Sixel));
        caps.sixel = false;
        assert_eq!(caps.image_protocol(), None);
    }
}
