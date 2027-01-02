use super::CellSize;
use image::{ImageFormat, ImageReader};
use std::io::Cursor;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageSize {
    pub cols: u16,
    pub rows: u16,
}

impl ImageSize {
    pub fn fit_rows(
        png: &[u8],
        rows: u16,
        cell: CellSize,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let dimensions =
            ImageReader::with_format(Cursor::new(png), ImageFormat::Png).into_dimensions()?;

        Ok(Self::from_dimensions(dimensions, rows, cell))
    }

    fn from_dimensions((width, height): (u32, u32), rows: u16, cell: CellSize) -> Self {
        let rows = rows.max(1);
        let scaled_width =
            f64::from(rows) * f64::from(cell.height) * f64::from(width) / f64::from(height.max(1));
        let cols = (scaled_width / f64::from(cell.width.max(1))).round() as u16;

        Self {
            cols: cols.max(1),
            rows,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cols(dimensions: (u32, u32), cell: CellSize) -> u16 {
        ImageSize::from_dimensions(dimensions, 10, cell).cols
    }

    #[test]
    fn keeps_aspect_ratio() {
        let cell = CellSize::default();
        assert_eq!(cols((1200, 1200), cell), 20);
        assert_eq!(cols((300, 600), cell), 10);
        assert_eq!(cols((600, 300), cell), 40);
        assert_eq!(cols((1, 10_000), cell), 1);
    }

    #[test]
    fn respects_cell_size() {
        let cell = CellSize {
            width: 9,
            height: 19,
        };
        assert_eq!(cols((1200, 1200), cell), 21);
    }

    #[test]
    fn reads_png_dimensions() {
        let mut png = Cursor::new(Vec::new());
        image::RgbaImage::new(30, 60)
            .write_to(&mut png, ImageFormat::Png)
            .unwrap();

        let size = ImageSize::fit_rows(png.get_ref(), 10, CellSize::default()).unwrap();
        assert_eq!(size, ImageSize { cols: 10, rows: 10 });
    }
}
