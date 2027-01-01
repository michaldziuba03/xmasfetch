use super::CellSize;
use image::{ImageFormat, RgbaImage, imageops};
use std::{
    collections::HashMap,
    io::{self, Write},
};

const MAX_COLORS: usize = 256;
const BAND_HEIGHT: usize = 6;
const ALPHA_THRESHOLD: u8 = 128;

type Color = [u8; 3];

pub fn draw_png(buf: &[u8], cols: u16, cell: CellSize) -> Result<(), Box<dyn std::error::Error>> {
    let image = image::load_from_memory_with_format(buf, ImageFormat::Png)?.into_rgba8();
    let width = u32::from(cols.max(1)) * u32::from(cell.width.max(1));
    let image = scale_to_width(image, width);

    let mut sixels = Vec::new();
    encode(&image, &mut sixels)?;
    sixels.push(b'\n');

    let mut stdout = io::stdout().lock();
    stdout.write_all(&sixels)?;
    stdout.flush()?;

    Ok(())
}

fn scale_to_width(mut image: RgbaImage, width: u32) -> RgbaImage {
    let height = u64::from(image.height()) * u64::from(width) / u64::from(image.width());
    let height = u32::try_from(height).unwrap_or(u32::MAX).max(1);

    // Premultiply, or else the invisible color of transparent pixels bleeds into the edges.
    for pixel in image.pixels_mut() {
        let [r, g, b, a] = pixel.0;
        let mul = |c: u8| (u16::from(c) * u16::from(a) / 255) as u8;
        pixel.0 = [mul(r), mul(g), mul(b), a];
    }

    let mut scaled = imageops::resize(&image, width, height, imageops::FilterType::Triangle);

    for pixel in scaled.pixels_mut() {
        let [r, g, b, a] = pixel.0;
        if a > 0 {
            let div = |c: u8| (u16::from(c) * 255 / u16::from(a)).min(255) as u8;
            pixel.0 = [div(r), div(g), div(b), a];
        }
    }

    scaled
}

fn encode(image: &RgbaImage, out: &mut impl Write) -> io::Result<()> {
    let width = image.width() as usize;
    let pixels: Vec<Option<Color>> = image
        .pixels()
        .map(|pixel| {
            let [r, g, b, a] = pixel.0;
            (a >= ALPHA_THRESHOLD).then(|| [r, g, b].map(to_percent))
        })
        .collect();
    let (palette, registers) = quantize(&pixels);

    write!(out, "\x1bP0;1;0q\"1;1;{};{}", width, image.height())?;
    for (register, [r, g, b]) in palette.iter().enumerate() {
        write!(out, "#{register};2;{r};{g};{b}")?;
    }

    let mut rows = vec![0u8; palette.len() * width];
    let mut used = vec![false; palette.len()];

    for (band_index, band) in pixels.chunks(width * BAND_HEIGHT).enumerate() {
        rows.fill(0);
        used.fill(false);
        for (i, color) in band.iter().enumerate() {
            if let Some(color) = color {
                let register = registers[color];
                rows[register * width + i % width] |= 1 << (i / width);
                used[register] = true;
            }
        }

        if band_index > 0 {
            out.write_all(b"-")?;
        }
        let mut first = true;
        for (register, row) in rows.chunks(width).enumerate() {
            if !used[register] {
                continue;
            }
            if !first {
                out.write_all(b"$")?;
            }
            first = false;
            write!(out, "#{register}")?;
            write_row(row, out)?;
        }
    }

    out.write_all(b"\x1b\\")
}

fn write_row(row: &[u8], out: &mut impl Write) -> io::Result<()> {
    let len = row.iter().rposition(|&bits| bits != 0).map_or(0, |i| i + 1);

    for run in row[..len].chunk_by(|a, b| a == b) {
        let sixel = b'?' + run[0];
        if run.len() > 3 {
            write!(out, "!{}{}", run.len(), char::from(sixel))?;
        } else {
            out.write_all(&[sixel; 3][..run.len()])?;
        }
    }

    Ok(())
}

fn to_percent(channel: u8) -> u8 {
    ((u16::from(channel) * 100 + 127) / 255) as u8
}

fn quantize(pixels: &[Option<Color>]) -> (Vec<Color>, HashMap<Color, usize>) {
    let mut histogram: HashMap<Color, u64> = HashMap::new();
    for color in pixels.iter().flatten() {
        *histogram.entry(*color).or_default() += 1;
    }
    let mut colors: Vec<(Color, u64)> = histogram.into_iter().collect();
    colors.sort_unstable();

    let mut boxes: Vec<&mut [(Color, u64)]> = Vec::with_capacity(MAX_COLORS);
    if !colors.is_empty() {
        boxes.push(&mut colors);
    }

    while boxes.len() < MAX_COLORS {
        let Some((index, channel)) = boxes
            .iter()
            .enumerate()
            .filter(|(_, colors)| colors.len() > 1)
            .max_by_key(|(_, colors)| {
                let population: u64 = colors.iter().map(|(_, count)| count).sum();
                population * u64::from(widest_channel(colors).1)
            })
            .map(|(index, colors)| (index, widest_channel(colors).0))
        else {
            break;
        };

        let colors = boxes.swap_remove(index);
        colors.sort_unstable_by_key(|(color, _)| (color[channel], *color));
        let (low, high) = colors.split_at_mut(median(colors));
        boxes.push(low);
        boxes.push(high);
    }

    let mut palette = Vec::with_capacity(boxes.len());
    let mut registers = HashMap::new();
    for (register, colors) in boxes.iter().enumerate() {
        palette.push(average(colors));
        registers.extend(colors.iter().map(|(color, _)| (*color, register)));
    }

    (palette, registers)
}

fn widest_channel(colors: &[(Color, u64)]) -> (usize, u8) {
    let mut min = [u8::MAX; 3];
    let mut max = [0; 3];
    for (color, _) in colors {
        for channel in 0..3 {
            min[channel] = min[channel].min(color[channel]);
            max[channel] = max[channel].max(color[channel]);
        }
    }

    (0..3)
        .map(|channel| (channel, max[channel].saturating_sub(min[channel])))
        .max_by_key(|&(_, range)| range)
        .unwrap_or_default()
}

fn median(colors: &[(Color, u64)]) -> usize {
    let population: u64 = colors.iter().map(|(_, count)| count).sum();
    let mut seen = 0;
    let index = colors
        .iter()
        .position(|(_, count)| {
            seen += count;
            seen * 2 >= population
        })
        .unwrap_or_default();

    (index + 1).min(colors.len() - 1)
}

fn average(colors: &[(Color, u64)]) -> Color {
    let population: u64 = colors.iter().map(|(_, count)| count).sum();
    [0, 1, 2].map(|channel| {
        let sum: u64 = colors
            .iter()
            .map(|(color, count)| u64::from(color[channel]) * count)
            .sum();
        ((sum + population / 2) / population) as u8
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    const RED: Rgba<u8> = Rgba([255, 0, 0, 255]);
    const BLUE: Rgba<u8> = Rgba([0, 0, 255, 255]);
    const CLEAR: Rgba<u8> = Rgba([0, 255, 0, 0]);

    fn encode_to_string(image: &RgbaImage) -> String {
        let mut out = Vec::new();
        encode(image, &mut out).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn encodes_colors_and_bands() {
        let image = RgbaImage::from_fn(5, 7, |x, _| if x < 4 { RED } else { BLUE });
        assert_eq!(
            encode_to_string(&image),
            "\x1bP0;1;0q\"1;1;5;7#0;2;100;0;0#1;2;0;0;100\
             #0!4~$#1!4?~-#0!4@$#1!4?@\x1b\\"
        );
    }

    #[test]
    fn leaves_out_transparent_pixels() {
        let image = RgbaImage::from_fn(3, 1, |x, _| if x == 1 { RED } else { CLEAR });
        assert_eq!(
            encode_to_string(&image),
            "\x1bP0;1;0q\"1;1;3;1#0;2;100;0;0#0?@\x1b\\"
        );

        let image = RgbaImage::from_pixel(2, 2, CLEAR);
        assert_eq!(encode_to_string(&image), "\x1bP0;1;0q\"1;1;2;2\x1b\\");
    }

    #[test]
    fn limits_palette() {
        let pixels: Vec<_> = (0..=100)
            .flat_map(|r| (0..=100).map(move |g| Some([r, g, 50])))
            .collect();
        let (palette, registers) = quantize(&pixels);
        assert_eq!(palette.len(), MAX_COLORS);
        for (color, register) in registers {
            for channel in 0..3 {
                assert!(color[channel].abs_diff(palette[register][channel]) <= 10);
            }
        }
    }

    #[test]
    fn keeps_exact_colors_when_they_fit() {
        let pixels: Vec<_> = (0..=100).map(|c| Some([c, 0, 100 - c])).collect();
        let (palette, registers) = quantize(&pixels);
        assert_eq!(palette.len(), 101);
        assert!(registers.iter().all(|(color, &i)| palette[i] == *color));
    }

    #[test]
    fn scaling_preserves_aspect_and_edge_colors() {
        let image = RgbaImage::from_fn(40, 20, |x, _| if x < 21 { RED } else { CLEAR });
        let scaled = scale_to_width(image, 10);
        assert_eq!(scaled.dimensions(), (10, 5));
        for pixel in scaled.pixels().filter(|p| p.0[3] >= ALPHA_THRESHOLD) {
            assert!(pixel.0[0] >= 250 && pixel.0[1] == 0, "{pixel:?}");
        }
    }
}
