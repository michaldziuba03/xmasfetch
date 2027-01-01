use std::time::Duration;

pub struct Memory {
    pub total: u64,
    pub used: u64,
}

#[derive(Default)]
pub struct Readout {
    pub user: Option<String>,
    pub host: Option<String>,
    pub os: Option<String>,
    pub kernel: Option<String>,
    pub mem: Option<Memory>,
    pub uptime: Option<Duration>,
    pub shell: Option<String>,
}

#[cfg(target_os = "windows")]
pub mod win32;

#[cfg(target_family = "unix")]
mod unix;

#[cfg(any(target_os = "linux", target_os = "android"))]
pub mod linux;

#[cfg(any(
    target_os = "freebsd",
    target_os = "dragonfly",
    target_os = "openbsd",
    target_os = "netbsd"
))]
pub mod bsd;
