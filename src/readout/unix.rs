use libc::{getpwuid, getuid, uname, utsname};
use std::ffi::CStr;

#[cfg(not(target_os = "android"))]
use std::collections::HashMap;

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

#[cfg(not(target_os = "android"))]
pub fn read_os_release() -> Result<String, Box<dyn std::error::Error>> {
    let os_release = std::fs::read_to_string("/etc/os-release")?;
    let mut map: HashMap<&str, &str> = HashMap::new();

    os_release.lines().for_each(|line| {
        if line.starts_with("PRETTY_NAME=") || line.starts_with("NAME=") {
            let mut parts = line.split("=");
            let key = parts.next();
            let val = parts.next();

            if key.is_some() && val.is_some() {
                map.insert(key.unwrap(), val.unwrap());
            }
        }
    });

    let name = map
        .get("PRETTY_NAME")
        .or(map.get("NAME"))
        .ok_or("No PRETTY_NAME or NAME entries in '/etc/os-release' file")?;

    Ok(name.trim_matches('"').to_string())
}
