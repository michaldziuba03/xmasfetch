mod ascii;
mod readout;
mod term;

const ARCH_LOGO: &[u8] = include_bytes!("./assets/arch.png");

fn main() {
    let term = term::Term::open().unwrap();
    let capabilities = term.capabilities();

    let readout = readout::Readout::new();
    let mem = readout.mem.unwrap();

    std::println!("{}@{}", readout.user.unwrap(), readout.host.unwrap());
    std::println!(
        "OS: {}\nKernel: {}\nMemory: {} MiB / {} MiB\nUptime: {}",
        &readout.os.unwrap(),
        &readout.kernel.unwrap(),
        mem.used / (1024 * 1024),
        mem.total / (1024 * 1024),
        readout.uptime.unwrap().as_secs(),
    );

    let cell_size = capabilities.cell_size;
    let logo_size = term::ImageSize::fit_rows(ARCH_LOGO, 10, cell_size).unwrap();

    match capabilities.image_protocol() {
        Some(term::ImageProtocol::Kitty) => {
            term::kitty::draw_png(ARCH_LOGO, logo_size).unwrap();
            std::println!();
        }
        Some(term::ImageProtocol::Sixel) => {
            term::sixel::draw_png(ARCH_LOGO, logo_size, cell_size).unwrap();
            std::println!();
        }
        None => {
            let palette = term::ansi::Palette::new(capabilities.colors);
            std::print!("{}", ascii::santa(&palette));
        }
    }
}
