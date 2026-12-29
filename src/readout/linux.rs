use crate::readout::{Memory, Readout};
use std::time::Duration;

impl Readout {
    pub fn new() -> Self {
        let mut readout = Self::default();
        readout.hostname = Some("test".to_string());
        readout.kernel = Some("test".to_string());
        readout.os = Some("Linux".to_string());
        readout.shell = Some("sh".to_string());
        readout.uptime = Some(Duration::from_millis(0));
        readout.uname = Some("test".to_string());
        readout.mem = Some(Memory {
            total: 8000 * 1024 * 1024,
            used: 4000 * 1024 * 1024,
        });

        readout
    }
}
