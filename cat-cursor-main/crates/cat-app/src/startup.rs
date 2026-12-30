//! Explicit per-user sign-in preference, edited only by the tray command.
use std::{
    io,
    os::windows::ffi::OsStrExt,
    ptr::{null, null_mut},
};
use windows_sys::{
    Win32::{
        Foundation::{ERROR_ALREADY_EXISTS, ERROR_FILE_NOT_FOUND, GetLastError},
        System::{Registry::*, Threading::CreateMutexW},
        UI::WindowsAndMessaging::{MB_ICONWARNING, MB_OK, MessageBoxW},
    },
    core::w,
};
const RUN: *const u16 = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const NAME: *const u16 = w!("CatCursor3DEcoMeow");

pub fn already_open() -> bool {
    // Windows closes this process-lifetime handle on exit, including crashes.
    unsafe {
        let h = CreateMutexW(null(), 0, w!("Local\\CatCursor3D.EcoMeow.Tray"));
        !h.is_null() && GetLastError() == ERROR_ALREADY_EXISTS
    }
}

fn quoted(path: &std::path::Path) -> Vec<u16> {
    std::iter::once(34)
        .chain(path.as_os_str().encode_wide())
        .chain([34, 0])
        .collect()
}
fn read() -> io::Result<Vec<u16>> {
    let mut data = vec![0u16; 1024];
    let mut len = (data.len() * 2) as u32;
    let code = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN,
            NAME,
            RRF_RT_REG_SZ,
            null_mut(),
            data.as_mut_ptr().cast(),
            &mut len,
        )
    };
    match code {
        ERROR_FILE_NOT_FOUND => Ok(vec![]),
        0 => {
            data.truncate(len as usize / 2);
            Ok(data)
        }
        e => Err(io::Error::from_raw_os_error(e as i32)),
    }
}
pub fn enabled() -> bool {
    std::env::current_exe().is_ok_and(|p| read().is_ok_and(|v| v == quoted(&p)))
}
fn toggle() -> io::Result<()> {
    let cmd = quoted(&std::env::current_exe()?);
    let old = read()?;
    let enable = old != cmd;
    if enable && cmd.len() > 260 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Move the app to a shorter path.",
        ));
    }
    let code = unsafe {
        if enable {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                RUN,
                NAME,
                REG_SZ,
                cmd.as_ptr().cast(),
                (cmd.len() * 2) as u32,
            )
        } else {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, NAME)
        }
    };
    if code != 0 {
        return Err(io::Error::from_raw_os_error(code as i32));
    }
    if enabled() != enable {
        return Err(io::Error::other("Could not verify startup preference."));
    }
    Ok(())
}
pub fn notify(text: &str) {
    let msg: Vec<_> = text.encode_utf16().chain([0]).collect();
    unsafe {
        MessageBoxW(
            null_mut(),
            msg.as_ptr(),
            w!("Cat Cursor 3D • Eco Meow"),
            MB_OK | MB_ICONWARNING,
        );
    }
}
pub fn change() -> bool {
    if let Err(e) = toggle() {
        notify(&format!("Could not change Start at Login.\n{e}"));
    }
    enabled()
}
#[cfg(test)]
mod tests {
    #[test]
    fn quotes_spaces_and_unicode() {
        let cmd = super::quoted(std::path::Path::new(r"C:\Mèo con\Cat.exe"));
        assert_eq!(
            String::from_utf16(&cmd).unwrap(),
            "\"C:\\Mèo con\\Cat.exe\"\0"
        );
    }
}
