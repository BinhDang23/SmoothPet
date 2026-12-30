//! Running programs, the memory they hold, and ending them.
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
use windows::Win32::System::Threading::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Task {
    pub name: String,
    pub pids: Vec<u32>,
    pub bytes: u64,
    /// Its program file, for the logo.
    pub path: String,
}

/// Parts of Windows and of this shell, which are never offered for ending.
const KEPT: [&str; 14] = [
    "explorer.exe", "smooth.exe", "dwm.exe", "csrss.exe", "winlogon.exe", "services.exe", "lsass.exe", "svchost.exe",
    "sihost.exe", "fontdrvhost.exe", "ctfmon.exe", "taskhostw.exe", "conhost.exe", "runtimebroker.exe",
];

fn session(pid: u32) -> Option<u32> {
    let mut s = 0;
    unsafe { ProcessIdToSessionId(pid, &mut s) }.ok().map(|_| s)
}

/// The user's own programs, those of one name added together.
pub fn list() -> Vec<Task> {
    let mut all: Vec<Task> = Vec::new();
    let me = std::process::id();
    let mine = session(me);
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return all };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(snap, &mut e).is_ok();
        while more {
            let pid = e.th32ProcessID;
            let len = e.szExeFile.iter().position(|c| *c == 0).unwrap_or(e.szExeFile.len());
            let name = String::from_utf16_lossy(&e.szExeFile[..len]);
            if pid != me && session(pid) == mine && !KEPT.iter().any(|k| name.eq_ignore_ascii_case(k)) {
                // One that will not open belongs to someone with more rights, and could not be ended either.
                if let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
                    let mut m = PROCESS_MEMORY_COUNTERS::default();
                    let ok = K32GetProcessMemoryInfo(h, &mut m, size_of::<PROCESS_MEMORY_COUNTERS>() as u32).as_bool();
                    let mut wide = [0u16; 520];
                    let mut n = wide.len() as u32;
                    let found = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, windows::core::PWSTR(wide.as_mut_ptr()), &mut n).is_ok();
                    let path = if found { String::from_utf16_lossy(&wide[..n as usize]) } else { String::new() };
                    let _ = CloseHandle(h);
                    if ok {
                        let bytes = m.WorkingSetSize as u64;
                        match all.iter_mut().find(|t| t.name.eq_ignore_ascii_case(&name)) {
                            Some(t) => {
                                t.pids.push(pid);
                                t.bytes += bytes;
                            }
                            None => all.push(Task { name, pids: vec![pid], bytes, path }),
                        }
                    }
                }
            }
            more = Process32NextW(snap, &mut e).is_ok();
        }
        let _ = CloseHandle(snap);
    }
    all
}

pub fn end(pids: &[u32]) {
    for pid in pids {
        unsafe {
            if let Ok(h) = OpenProcess(PROCESS_TERMINATE, false, *pid) {
                let _ = TerminateProcess(h, 1);
                let _ = CloseHandle(h);
            }
        }
    }
}
