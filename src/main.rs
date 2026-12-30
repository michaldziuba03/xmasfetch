mod readout;

fn main() {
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
}
