use crate::readout::{Memory, Readout, unix};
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

        readout.mem = Some(Memory {
            total: 8000 * 1024 * 1024,
            used: 4000 * 1024 * 1024,
        });

        readout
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
