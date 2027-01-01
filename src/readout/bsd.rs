use crate::readout::{Memory, Readout, unix};
use libc::{CTL_KERN, KERN_BOOTTIME, c_int, timeval};
use std::mem::{MaybeUninit, size_of};
use std::time::{Duration, SystemTime};

#[cfg(target_os = "freebsd")]
type PageCount = u32;
#[cfg(target_os = "dragonfly")]
type PageCount = libc::c_ulong;
#[cfg(target_os = "openbsd")]
type PageCount = c_int;
#[cfg(target_os = "netbsd")]
type PageCount = i64;

#[cfg(target_os = "openbsd")]
const VM_UVMEXP: c_int = 4;
#[cfg(target_os = "netbsd")]
const VM_UVMEXP: c_int = 5;

impl Readout {
    pub fn new() -> Self {
        let mut readout = Self::default();

        let uname_result = unix::read_uname()
            .inspect_err(|e| log::warn!("Unable to make kernel readout: {e}"))
            .ok();

        if let Some(u) = uname_result {
            readout.os = Some(Self::read_os(&u.kernel));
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

        readout.mem = Self::read_memory()
            .inspect_err(|e| log::warn!("Unable to make memory readout: {e}"))
            .ok();

        readout
    }

    fn read_os(kernel: &str) -> String {
        unix::read_os_release().unwrap_or_else(|_| {
            let name = match std::env::consts::OS {
                "freebsd" => "FreeBSD",
                "dragonfly" => "DragonFly BSD",
                "openbsd" => "OpenBSD",
                "netbsd" => "NetBSD",
                other => other,
            };

            format!("{name} {kernel}")
        })
    }

    fn read_memory() -> Result<Memory, Box<dyn std::error::Error>> {
        let page_size = read_sysconf(libc::_SC_PAGESIZE)?;
        let total = read_sysconf(libc::_SC_PHYS_PAGES)? * page_size;
        let available = read_available_pages()? * page_size;

        Ok(Memory {
            total,
            used: total.saturating_sub(available),
        })
    }

    fn read_uptime() -> Result<Duration, Box<dyn std::error::Error>> {
        let boot: timeval = read_sysctl(&[CTL_KERN, KERN_BOOTTIME])?;
        let boot_time = Duration::from_secs(boot.tv_sec.try_into()?)
            + Duration::from_micros(boot.tv_usec.try_into()?);

        Ok(SystemTime::now().duration_since(SystemTime::UNIX_EPOCH + boot_time)?)
    }
}

#[cfg(any(target_os = "freebsd", target_os = "dragonfly"))]
fn read_available_pages() -> Result<u64, Box<dyn std::error::Error>> {
    let free: PageCount = read_sysctl_by_name(c"vm.stats.vm.v_free_count")?;
    let inactive: PageCount = read_sysctl_by_name(c"vm.stats.vm.v_inactive_count")?;
    let cache: PageCount = read_sysctl_by_name(c"vm.stats.vm.v_cache_count")?;

    Ok(u64::from(free) + u64::from(inactive) + u64::from(cache))
}

#[cfg(any(target_os = "openbsd", target_os = "netbsd"))]
fn read_available_pages() -> Result<u64, Box<dyn std::error::Error>> {
    let uvmexp: [PageCount; 256] = read_sysctl(&[libc::CTL_VM, VM_UVMEXP])?;
    let [_, _, _, _, free, _, inactive, ..] = uvmexp;

    Ok(u64::try_from(free)? + u64::try_from(inactive)?)
}

fn read_sysconf(name: c_int) -> Result<u64, Box<dyn std::error::Error>> {
    let value = unsafe { libc::sysconf(name) };

    Ok(u64::try_from(value).map_err(|_| format!("sysconf({name}) failed"))?)
}

fn read_sysctl<T: Copy>(mib: &[c_int]) -> std::io::Result<T> {
    let mut value = MaybeUninit::<T>::zeroed();
    let mut size = size_of::<T>();

    unsafe {
        let status = libc::sysctl(
            mib.as_ptr(),
            mib.len() as libc::c_uint,
            value.as_mut_ptr().cast(),
            &mut size,
            std::ptr::null_mut(),
            0,
        );
        if status != 0 {
            return Err(std::io::Error::last_os_error());
        }

        Ok(value.assume_init())
    }
}

#[cfg(any(target_os = "freebsd", target_os = "dragonfly"))]
fn read_sysctl_by_name<T: Copy>(name: &std::ffi::CStr) -> std::io::Result<T> {
    let mut value = MaybeUninit::<T>::zeroed();
    let mut size = size_of::<T>();

    unsafe {
        let status = libc::sysctlbyname(
            name.as_ptr(),
            value.as_mut_ptr().cast(),
            &mut size,
            std::ptr::null_mut(),
            0,
        );
        if status != 0 {
            return Err(std::io::Error::last_os_error());
        }

        Ok(value.assume_init())
    }
}
