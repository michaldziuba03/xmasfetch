use crate::readout::{Memory, Readout, unix};
use std::collections::HashMap;
use std::fs::read_to_string;
use std::time::Duration;

impl Readout {
    pub fn new() -> Self {
        let mut readout = Self::default();

        let uname_result = unix::read_uname()
            .inspect_err(|e| log::warn!("Unable to make kernel readout: {e}"))
            .ok();

        if let Some(u) = uname_result {
            readout.host = Some(u.host);
            readout.kernel = Some(u.kernel);
        }

        let passwd_result = unix::read_passwd()
            .inspect_err(|e| log::warn!("Unable to make user readout: {e}"))
            .ok();

        if let Some(p) = passwd_result {
            readout.user = Some(p.user);
            readout.shell = Some(p.shell);
        }

        readout.uptime = Self::read_uptime()
            .inspect_err(|e| log::warn!("Unable to make uptime readout: {e}"))
            .ok();

        readout.os = Some(Self::read_os());

        readout.mem = Self::read_memory()
            .inspect_err(|e| log::warn!("Unable to make memory readout: {e}"))
            .ok();

        readout
    }

    #[cfg(target_os = "linux")]
    fn read_os() -> String {
        unix::read_os_release()
            .inspect_err(|e| log::warn!("Unable to make OS readout: {e}"))
            .unwrap_or_else(|_| "Linux".to_string())
    }

    #[cfg(target_os = "android")]
    fn read_os() -> String {
        read_property(c"ro.build.version.release")
            .inspect_err(|e| log::warn!("Unable to make OS readout: {e}"))
            .map_or_else(|_| "Android".to_string(), |v| format!("Android {v}"))
    }

    fn read_memory() -> Result<Memory, Box<dyn std::error::Error>> {
        let mut map: HashMap<&str, u64> = HashMap::new();
        let meminfo_file = read_to_string("/proc/meminfo")?;
        for line in meminfo_file.lines() {
            let mut parts = line.split_whitespace();
            if let (Some(k), Some(v)) = (parts.next(), parts.next()) {
                let key = k.trim_end_matches(':');
                let val: u64 = v.parse()?;
                map.insert(key, val);
            }
        }

        let total = map
            .get("MemTotal")
            .ok_or("no MemTotal entry in '/proc/meminfo' file")?;

        let available = map
            .get("MemAvailable")
            .ok_or("no MemAvailable entry in '/proc/meminfo' file")?;

        Ok(Memory {
            total: total * 1024,
            used: (total * 1024) - (available * 1024),
        })
    }

    fn read_uptime() -> Result<Duration, Box<dyn std::error::Error>> {
        let mut time: libc::timespec = unsafe { std::mem::zeroed() };
        if unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut time) } != 0 {
            return Err(std::io::Error::last_os_error())?;
        }

        Ok(Duration::new(
            time.tv_sec.try_into()?,
            time.tv_nsec.try_into()?,
        ))
    }
}

#[cfg(target_os = "android")]
fn read_property(name: &std::ffi::CStr) -> Result<String, Box<dyn std::error::Error>> {
    let mut buf = [0u8; libc::PROP_VALUE_MAX as usize];
    let len = unsafe { libc::__system_property_get(name.as_ptr(), buf.as_mut_ptr().cast()) };
    if len <= 0 {
        return Err(format!("property {name:?} is not set"))?;
    }

    Ok(std::ffi::CStr::from_bytes_until_nul(&buf)?
        .to_string_lossy()
        .into_owned())
}
