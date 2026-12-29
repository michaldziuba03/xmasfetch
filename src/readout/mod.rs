use std::time::Duration;

pub struct Memory {
    pub total: u64,
    pub used: u64,
}

#[derive(Default)]
pub struct Readout {
    pub uname: Option<String>,
    pub hostname: Option<String>,
    pub os: Option<String>,
    pub kernel: Option<String>,
    pub mem: Option<Memory>,
    pub uptime: Option<Duration>,
    pub shell: Option<String>,
}

#[cfg(target_os = "windows")]
pub mod win32;

#[cfg(target_os = "linux")]
pub mod linux;
