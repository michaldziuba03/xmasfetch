use std::ffi::CStr;

use libc::{uname, utsname};

pub struct Uname {
    pub kernel: String,
    pub host: String,
}

pub fn read_uname() -> Result<Uname, Box<dyn std::error::Error>> {
    let mut u: utsname = unsafe { std::mem::zeroed() };
    let s = unsafe { uname(&mut u) };
    if s < 0 {
        return Err("System call 'uname' failed")?;
    }

    let kernel = unsafe { CStr::from_ptr(u.release.as_ptr()) }
        .to_string_lossy()
        .into_owned();

    let host = unsafe { CStr::from_ptr(u.nodename.as_ptr()) }
        .to_string_lossy()
        .into_owned();

    Ok(Uname { kernel, host })
}
