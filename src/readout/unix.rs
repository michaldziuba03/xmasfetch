use libc::{getpwuid, getuid, uname, utsname};
use std::ffi::CStr;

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

pub struct Passwd {
    pub user: String,
    pub shell: String,
}

pub fn read_passwd() -> Result<Passwd, Box<dyn std::error::Error>> {
    let (user, shell) = unsafe {
        let pw = getpwuid(getuid())
            .as_ref()
            .ok_or("getpwuid returned null")?;

        (
            CStr::from_ptr(pw.pw_name).to_string_lossy().into_owned(),
            CStr::from_ptr(pw.pw_shell).to_string_lossy().into_owned(),
        )
    };

    Ok(Passwd { user, shell })
}
