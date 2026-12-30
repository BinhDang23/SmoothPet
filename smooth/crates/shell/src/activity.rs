//! Sample local signals on a worker. A running process never implies a percentage.
use smooth_platform::{apps, tray, util, wins};
use std::{collections::HashMap, time::Duration};
use windows::Win32::{Foundation::CloseHandle, System::Diagnostics::ToolHelp::*, UI::Shell::FOLDERID_Downloads};
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Item {
    pub name: String,
    pub detail: String,
    pub progress: Option<u32>,
}
pub struct Report {
    pub build_exit: Option<bool>,
    pub items: Vec<Item>,
    pub tray: Vec<tray::Icon>,
}
fn family(exe: &str) -> Option<&'static str> {
    Some(match exe {
        "rustc.exe" | "msbuild.exe" | "ninja.exe" | "gcc.exe" | "g++.exe" | "cl.exe" | "clang.exe" | "clang++.exe" | "javac.exe" | "cargo.exe" | "esbuild.exe" | "csc.exe" | "cmake.exe" => "Build",
        "7zg.exe" | "7z.exe" | "unrar.exe" | "tar.exe" | "rar.exe" => "Archive",
        "setup.exe" | "installer.exe" | "winget.exe" | "updateinstaller.exe" => "Installer",
        n if n.ends_with("-setup.exe") || n.ends_with("installer.exe") => "Installer",
        _ => return None,
    })
}
fn percent(s: &str) -> Option<u32> {
    for (end, _) in s.match_indices('%') {
        let a = s[..end].trim_end();
        let n = a.rsplit(|c: char| !c.is_ascii_digit()).next()?;
        if let Ok(p @ 0..=100) = n.parse::<u32>() {
            return Some(p);
        }
    }
    None
}
fn download(file: &std::path::Path) -> Option<Item> {
    let name = file.file_name()?.to_string_lossy().into_owned();
    let ext = file.extension()?.to_str()?.to_ascii_lowercase();
    if !matches!(ext.as_str(), "part" | "crdownload" | "download" | "partial" | "aria2") {
        return None;
    }
    let m = file.metadata().ok()?;
    if !m.is_file() || m.modified().ok()?.elapsed().ok()?.as_secs() > 90 {
        return None;
    }
    let bytes = if ext == "aria2" { file.with_extension("").metadata().ok()?.len() } else { m.len() };
    Some(Item { name: "Download".into(), detail: format!("{:.1} MB  ·  {}", bytes as f64 / 1048576., name), progress: None })
}
fn inspect(live: bool, background: bool, titles: &HashMap<u32, String>) -> Report {
    use windows::Win32::System::Threading::{OpenProcess,PROCESS_QUERY_LIMITED_INFORMATION,GetExitCodeProcess};
    use windows::Win32::Foundation::HANDLE;
    static BUILDS: std::sync::Mutex<Vec<(u32,usize)>>=std::sync::Mutex::new(Vec::new());
    let mut tracked=BUILDS.lock().unwrap_or_else(|e|e.into_inner());
    let mut build_exit=None;
    tracked.retain(|&(_,raw)|unsafe{
        let h=HANDLE(raw as _);
        let mut code=259;
        if live && GetExitCodeProcess(h,&mut code).is_ok() {
            if code==259{return true;}
            build_exit=Some(build_exit.unwrap_or(true) && code==0);
        }
        let _=CloseHandle(h);
        false
    });
    let mut items = vec![];
    let mut tray = vec![];
    let mut names = HashMap::new();
    if live {
        if let Some(files) = apps::known_dir(&FOLDERID_Downloads).and_then(|p| std::fs::read_dir(p).ok()) {
            items.extend(files.flatten().filter_map(|f| download(&f.path())).take(12));
        }
    }
    unsafe {
        if let Ok(h) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) {
            let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
            let mut more = Process32FirstW(h, &mut e).is_ok();
            while more {
                let name = String::from_utf16_lossy(&e.szExeFile[..e.szExeFile.iter().position(|c| *c == 0).unwrap_or(e.szExeFile.len())]).to_lowercase();
                let pid = e.th32ProcessID;
                if live {
                    let title = titles.get(&pid).map(|x| x.to_lowercase()).unwrap_or_default();
                    let p = percent(&title);
                    let family = if ["extract", "giải nén", "unpack"].iter().any(|k| title.contains(k)) && (p.is_some() || name == "winrar.exe") {
                        Some("Extract")
                    } else if name == "msiexec.exe" && !title.is_empty() {
                        Some("Installer")
                    } else if p.is_some() && ["install", "cài đặt", "setup"].iter().any(|k| title.contains(k)) {
                        Some("Installer")
                    } else if p.is_some() && ["download", "đang tải"].iter().any(|k| title.contains(k)) {
                        Some("Download")
                    } else if name == "winrar.exe" && p.is_some() {
                        Some("Archive")
                    } else {
                        family(&name)
                    };
                    if family==Some("Build") && tracked.len()<64 && !tracked.iter().any(|(p,_)|*p==pid) {
                        if let Ok(h)=OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION,false,pid){tracked.push((pid,h.0 as usize));}
                    }
                    if let Some(kind) = family {
                        if !items.iter().any(|a| a.detail == name && a.progress == p) {
                            items.push(Item { name: kind.into(), detail: name.clone(), progress: p });
                        }
                    }
                }
                if background && matches!(name.as_str(), "ngosen-tray.exe" | "stiq.exe" | "sticker.exe" | "stickies.exe" | "stickynotes.exe") {
                    names.insert(pid, name);
                }
                more = Process32NextW(h, &mut e).is_ok();
            }
            let _ = CloseHandle(h);
        }
    }
    if !names.is_empty() {
        for h in wins::all() {
            let pid = wins::pid(h);
            let Some(name) = names.get(&pid) else { continue };
            let class = wins::class(h);
            let rust = class == "tray_icon_app";
            if !rust && class != "NgoSenTray" && !matches!(name.as_str(), "sticker.exe" | "stickies.exe" | "stickynotes.exe") {
                continue;
            }
            let Some(path) = util::process_path(pid) else { continue };
            let label = match name.as_str() {
                "ngosen-tray.exe" => "Ngó Sen".into(),
                "stiq.exe" => "Stiq".into(),
                _ => util::file_stem(&path),
            };
            let icon = apps::icon(&path, 24, false);
            tray.push(tray::Icon::companion(h.0 as isize, label, icon, rust));
            names.remove(&pid);
        }
    }
    Report { items, tray, build_exit }
}
pub fn scan(link: crate::jobs::Link, live: bool, background: bool, windows: &[wins::Win]) {
    let titles = if live { windows.iter().map(|w| (w.pid, w.title.clone())).collect() } else { HashMap::new() };
    util::thread("Local activity", move || link.send(crate::jobs::Msg::Activity(inspect(live, background, &titles))));
}
pub fn interval(busy: bool) -> u64 {
    Duration::from_secs(if busy { 2 } else { 4 }).as_millis() as u64
}
#[test]
fn real_progress_only() {
    assert_eq!(percent("Extracting 37%"), Some(37));
    assert_eq!(percent("setup 101%"), None);
    assert_eq!(percent("foo"), None);
    assert_eq!(family("cargo.exe"), Some("Build"));
    assert_eq!(family("installer.exe"), Some("Installer"));
    assert_eq!(family("7zg.exe"), Some("Archive"));
    let path = std::env::temp_dir().join(format!("smooth-test-{}.crdownload", std::process::id()));
    std::fs::write(&path, [0; 128]).unwrap();
    let job = download(&path);
    let _ = std::fs::remove_file(path);
    assert_eq!(job.unwrap().name, "Download");
}
#[test]
#[ignore = "Inspect the local tray without sending clicks"]
fn discover_companions() {
    unsafe {
        let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED);
    }
    let r = inspect(false, true, &Default::default());
    println!("Recognized {:?}", r.tray.iter().map(|t| (&t.tip, t.image.is_some())).collect::<Vec<_>>());
}
