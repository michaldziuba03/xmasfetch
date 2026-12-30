mod readout;
mod term;

fn main() {
    let readout = readout::Readout::new();
    let mem = readout.mem.unwrap();

    #[cfg(target_os = "windows")]
    term::win32::enable_ansi().unwrap();

    std::println!("{}@{}", readout.user.unwrap(), readout.host.unwrap());
    std::println!(
        "\x1b[31mOS: {}\nKernel: {}\nMemory: {} MiB / {} MiB\nUptime: {}",
        &readout.os.unwrap(),
        &readout.kernel.unwrap(),
        mem.used / (1024 * 1024),
        mem.total / (1024 * 1024),
        readout.uptime.unwrap().as_secs(),
    );
}
