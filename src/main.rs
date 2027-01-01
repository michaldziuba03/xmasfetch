mod ascii;
mod logger;
mod readout;
mod render;
mod term;

use readout::Readout;
use std::{env, error::Error, io};
use term::{ImageProtocol, ImageSize, Term, ansi::Palette, kitty, sixel};

const LOGO: &[u8] = include_bytes!("./assets/santa.png");
const LOGO_ROWS: u16 = 10;

fn main() -> Result<(), Box<dyn Error>> {
    if env::args_os().skip(1).any(|arg| arg == "--verbose") {
        logger::init();
    }

    let term = Term::open()?;
    let capabilities = term.capabilities();
    log::debug!("{capabilities:?}");

    let palette = Palette::new(capabilities.colors);
    let lines = render::readout_lines(&Readout::new(), &palette);
    let mut stdout = io::stdout().lock();

    let Some(protocol) = capabilities.image_protocol() else {
        render::row_by_row(&mut stdout, &ascii::santa(&palette), &lines)?;
        return Ok(());
    };

    let cell_size = capabilities.cell_size;
    let logo_size = ImageSize::fit_rows(LOGO, LOGO_ROWS, cell_size)?;
    render::side_by_side(&mut stdout, logo_size, &lines, || match protocol {
        ImageProtocol::Kitty => kitty::draw_png(LOGO, logo_size),
        ImageProtocol::Sixel => sixel::draw_png(LOGO, logo_size, cell_size),
    })
}
