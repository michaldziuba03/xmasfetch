mod readout;
mod term;

const ARCH_LOGO: &[u8] = include_bytes!("./assets/arch.png");

fn main() {
    let readout = readout::Readout::new();
    let mem = readout.mem.unwrap();

    term::Term::open().unwrap();

    std::println!("{}@{}", readout.user.unwrap(), readout.host.unwrap());
    std::println!(
        "\x1b[31mOS: {}\nKernel: {}\nMemory: {} MiB / {} MiB\nUptime: {}",
        &readout.os.unwrap(),
        &readout.kernel.unwrap(),
        mem.used / (1024 * 1024),
        mem.total / (1024 * 1024),
        readout.uptime.unwrap().as_secs(),
    );

    term::kitty::draw_png(ARCH_LOGO, 20).unwrap();
}
