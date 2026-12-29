mod platforms;

fn main() {
    let readout = platforms::win32::Readout::new();
    let mem = readout.mem.unwrap();

    std::println!("{}@{}", readout.uname.unwrap(), readout.hostname.unwrap());
    std::println!(
        "OS: {}\nKernel: {}\nMemory: {} MiB / {} MiB",
        &readout.os.unwrap(),
        &readout.kernel.unwrap(),
        mem.used / (1024 * 1024),
        mem.total / (1024 * 1024),
    );
}
