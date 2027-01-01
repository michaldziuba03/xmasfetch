use crate::readout::{Memory, Readout};
use serde::Deserialize;
use std::time::Duration;
use windows::Win32::System::{
    SystemInformation::{GetTickCount64, GlobalMemoryStatusEx, MEMORYSTATUSEX},
    WindowsProgramming::{GetComputerNameW, GetUserNameW},
};
use wmi::WMIConnection;

const UNLEN: usize = 256;

#[derive(Deserialize)]
#[serde(rename = "Win32_OperatingSystem")]
struct OperatingSystem {
    #[serde(rename = "Caption")]
    caption: String,
    #[serde(rename = "Version")]
    version: String,
    #[serde(rename = "OSArchitecture")]
    arch: String,
}

impl Readout {
    pub fn new() -> Self {
        let mut readout = Self::default();

        let os_info_result = Self::read_wmi()
            .inspect_err(|e| log::warn!("Unable to make OS readout: {e}"))
            .ok();
        if let Some(os_info) = os_info_result {
            readout.os = Some(format!("{} [{}]", os_info.caption, os_info.arch));
            readout.kernel = Some(os_info.version);
        }

        readout.mem = Self::read_memory()
            .inspect_err(|e| log::warn!("Unable to make memory readout: {e}"))
            .ok();
        readout.user = Self::read_username()
            .inspect_err(|e| log::warn!("Unable to make user readout: {e}"))
            .ok();
        readout.host = Self::read_hostname()
            .inspect_err(|e| log::warn!("Unable to make host readout: {e}"))
            .ok();
        readout.uptime = Some(Self::read_uptime());
        readout.shell = None;

        readout
    }

    fn read_wmi() -> Result<OperatingSystem, Box<dyn std::error::Error>> {
        let wmi_con = WMIConnection::new()?;
        let results: Vec<OperatingSystem> = wmi_con.query()?;

        let os = results
            .into_iter()
            .next()
            .ok_or("No results returned in WMI query")?;

        Ok(os)
    }

    fn read_memory() -> Result<Memory, Box<dyn std::error::Error>> {
        let mut ms: MEMORYSTATUSEX = MEMORYSTATUSEX::default();
        ms.dwLength = size_of::<MEMORYSTATUSEX>() as u32;

        unsafe { GlobalMemoryStatusEx(&mut ms)? };

        Ok(Memory {
            total: ms.ullTotalPhys,
            used: ms.ullTotalPhys - ms.ullAvailPhys,
        })
    }

    fn read_hostname() -> Result<String, Box<dyn std::error::Error>> {
        let mut hostname = [0u16; UNLEN + 1];
        let mut nsize = hostname.len() as u32;

        unsafe {
            let buf = windows::core::PWSTR(hostname.as_mut_ptr());
            GetComputerNameW(Some(buf), &mut nsize)?;
        }

        Ok(String::from_utf16_lossy(&hostname[..nsize as usize]))
    }

    fn read_username() -> Result<String, Box<dyn std::error::Error>> {
        let mut username = [0u16; UNLEN + 1];
        let mut nsize = username.len() as u32;

        unsafe {
            let buf = windows::core::PWSTR(username.as_mut_ptr());
            GetUserNameW(Some(buf), &mut nsize)?;
        }

        Ok(String::from_utf16_lossy(
            &username[..nsize.saturating_sub(1) as usize],
        ))
    }

    fn read_uptime() -> Duration {
        let uptime = unsafe { GetTickCount64() };
        Duration::from_millis(uptime)
    }
}
