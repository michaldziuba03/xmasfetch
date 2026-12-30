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

        readout.os = unix::read_os_release()
            .inspect_err(|e| log::warn!("Unable to make OS readout: {e}"))
            .ok();

        readout.mem = Self::read_memory()
            .inspect_err(|e| log::warn!("Unable to make memory readout: {e}"))
            .ok();

        readout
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
            .ok_or("No MemTotal entry in '/proc/meminfo' file")?;

        let available = map
            .get("MemAvailable")
            .ok_or("No MemAvailable entry in '/proc/meminfo' file")?;

        Ok(Memory {
            total: total * 1024,
            used: (total * 1024) - (available * 1024),
        })
    }

    fn read_uptime() -> Result<Duration, Box<dyn std::error::Error>> {
        let uptime_file = read_to_string("/proc/uptime")?;
        let uptime_str = uptime_file
            .split(" ")
            .next()
            .ok_or("unexpected '/proc/uptime' file format")?;

        let uptime: f64 = uptime_str.parse()?;

        Ok(Duration::from_secs_f64(uptime))
    }
}
