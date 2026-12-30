use crate::readout::{Memory, Readout, unix};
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

        readout.os = Some("Linux".to_string());
        readout.shell = Some("sh".to_string());
        readout.uptime = Some(Duration::from_millis(0));
        readout.user = Some("test".to_string());
        readout.mem = Some(Memory {
            total: 8000 * 1024 * 1024,
            used: 4000 * 1024 * 1024,
        });

        readout
    }
}
