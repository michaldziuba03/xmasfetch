use crate::{
    readout::{Memory, Readout},
    term::{ImageSize, ansi::Palette},
};
use std::{
    error::Error,
    io::{self, Write},
    time::Duration,
};

const GAP: usize = 3;
const MIB: u64 = 1024 * 1024;

pub fn readout_lines(readout: &Readout, palette: &Palette) -> Vec<String> {
    let Palette {
        red,
        green,
        bold,
        reset,
    } = palette;
    let mut lines = Vec::new();

    let names = [&readout.user, &readout.host];
    let names: Vec<&str> = names.into_iter().flatten().map(String::as_str).collect();
    if !names.is_empty() {
        let separator = "-".repeat(names.join("@").chars().count());
        let title = names
            .iter()
            .map(|name| format!("{bold}{green}{name}{reset}"))
            .collect::<Vec<_>>()
            .join("@");
        lines.extend([title, separator]);
    }

    let fields = [
        ("OS", readout.os.clone()),
        ("Kernel", readout.kernel.clone()),
        ("Uptime", readout.uptime.map(format_uptime)),
        ("Shell", readout.shell.clone()),
        ("Memory", readout.mem.as_ref().map(format_memory)),
    ];
    lines.extend(fields.into_iter().filter_map(|(label, value)| {
        value.map(|value| format!("{bold}{red}{label}{reset}: {value}"))
    }));

    let color_blocks = palette.color_blocks();
    if !color_blocks.is_empty() {
        lines.push(String::new());
        lines.extend(color_blocks);
    }

    lines
}

pub fn side_by_side(
    out: &mut impl Write,
    image_size: ImageSize,
    lines: &[String],
    draw_image: impl FnOnce() -> Result<(), Box<dyn Error>>,
) -> Result<(), Box<dyn Error>> {
    let height = usize::from(image_size.rows).max(lines.len());
    let text_offset = usize::from(image_size.cols) + GAP;

    // Scroll first: the saved cursor position would be off if drawing scrolled the screen.
    write!(out, "{}\x1b[{height}A\x1b7", "\n".repeat(height))?;
    draw_image()?;
    write!(out, "\x1b8")?;

    for line in lines {
        writeln!(out, "\r\x1b[{text_offset}C{line}")?;
    }
    write!(out, "{}", "\n".repeat(height - lines.len()))?;
    out.flush()?;

    Ok(())
}

pub fn row_by_row(out: &mut impl Write, art: &str, lines: &[String]) -> io::Result<()> {
    let art: Vec<&str> = art.lines().collect();
    let art_width = art.iter().map(|row| visible_width(row)).max().unwrap_or(0);

    for i in 0..art.len().max(lines.len()) {
        let row = art.get(i).copied().unwrap_or_default();
        write!(out, "{row}")?;
        if let Some(line) = lines.get(i) {
            let padding = art_width - visible_width(row) + GAP;
            write!(out, "{:padding$}{line}", "")?;
        }
        writeln!(out)?;
    }

    out.flush()
}

fn visible_width(text: &str) -> usize {
    let mut in_escape = false;
    text.chars()
        .filter(|&c| {
            let visible = !in_escape && c != '\x1b';
            in_escape = c == '\x1b' || (in_escape && c != 'm');
            visible
        })
        .count()
}

fn format_memory(memory: &Memory) -> String {
    format!("{} MiB / {} MiB", memory.used / MIB, memory.total / MIB)
}

fn format_uptime(uptime: Duration) -> String {
    let secs = uptime.as_secs();
    if secs < 60 {
        return format_unit(secs, "sec");
    }

    let mins = secs / 60;
    [
        (mins / (24 * 60), "day"),
        (mins / 60 % 24, "hour"),
        (mins % 60, "min"),
    ]
    .into_iter()
    .filter(|&(value, _)| value > 0)
    .map(|(value, unit)| format_unit(value, unit))
    .collect::<Vec<_>>()
    .join(", ")
}

fn format_unit(value: u64, unit: &str) -> String {
    let plural = if value == 1 { "" } else { "s" };
    format!("{value} {unit}{plural}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::term::ansi::ColorLevel;

    fn uptime(days: u64, hours: u64, mins: u64, secs: u64) -> String {
        let hours = days * 24 + hours;
        format_uptime(Duration::from_secs((hours * 60 + mins) * 60 + secs))
    }

    #[test]
    fn formats_uptime() {
        assert_eq!(uptime(0, 0, 0, 0), "0 secs");
        assert_eq!(uptime(0, 0, 0, 59), "59 secs");
        assert_eq!(uptime(0, 0, 1, 30), "1 min");
        assert_eq!(uptime(0, 5, 0, 0), "5 hours");
        assert_eq!(uptime(1, 1, 1, 0), "1 day, 1 hour, 1 min");
        assert_eq!(uptime(30, 0, 12, 0), "30 days, 12 mins");
        assert_eq!(uptime(400, 23, 59, 59), "400 days, 23 hours, 59 mins");
    }

    #[test]
    fn skips_missing_fields() {
        let palette = Palette::new(ColorLevel::None);
        assert!(readout_lines(&Readout::default(), &palette).is_empty());

        let readout = Readout {
            user: Some("santa".into()),
            host: Some("pole".into()),
            mem: Some(Memory {
                total: 2048 * MIB,
                used: 512 * MIB,
            }),
            ..Default::default()
        };
        assert_eq!(
            readout_lines(&readout, &palette),
            ["santa@pole", "----------", "Memory: 512 MiB / 2048 MiB"]
        );
    }

    #[test]
    fn shows_color_blocks_only_with_colors() {
        let palette = Palette::new(ColorLevel::Ansi16);
        let lines = readout_lines(&Readout::default(), &palette);
        assert_eq!(lines.len(), 3);
        assert!(lines[1].starts_with("\x1b[40m   \x1b[41m   "));
        assert!(lines[2].ends_with("\x1b[107m   \x1b[0m"));
        assert!(lines[1..].iter().all(|line| visible_width(line) == 24));
    }

    #[test]
    fn aligns_text_next_to_art() {
        let lines = ["one", "two", "three"].map(String::from);
        let mut out = Vec::new();
        row_by_row(&mut out, "\x1b[31m##\x1b[0m\n#\n", &lines).unwrap();
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "\x1b[31m##\x1b[0m   one\n#    two\n     three\n"
        );
    }

    #[test]
    fn ends_below_the_taller_side() {
        let size = ImageSize { cols: 4, rows: 3 };
        let render = |lines: &[String]| {
            let mut out = Vec::new();
            side_by_side(&mut out, size, lines, || Ok(())).unwrap();
            String::from_utf8(out).unwrap()
        };

        assert_eq!(
            render(&["a".into()]),
            "\n\n\n\x1b[3A\x1b7\x1b8\r\x1b[7Ca\n\n\n"
        );
        assert!(render(&vec!["a".into(); 5]).starts_with("\n\n\n\n\n\x1b[5A"));
    }
}
