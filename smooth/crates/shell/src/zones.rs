//! Snap only on an explicit Shift + title-bar drag. Work in physical pixels.
use serde_json::{json, Value};
use smooth_core::store;
use smooth_platform::{
    util,
    wins::{self, Win},
};
use std::collections::HashSet;
use windows::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
};
fn work(m: isize) -> Option<RECT> {
    let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe { GetMonitorInfoW(HMONITOR(m as _), &mut i).as_bool().then_some(i.rcWork) }
}
pub fn bounds(h: isize) -> Option<RECT> {
    let mut r = RECT::default();
    unsafe {
        GetWindowRect(HWND(h as _), &mut r).ok()?;
    }
    Some(r)
}
fn zones(r: RECT, k: i32) -> Vec<RECT> {
    let (x, y, w, h) = (r.left, r.top, r.right - r.left, r.bottom - r.top);
    let mut result = vec![];
    let mut add = |l: i32, t: i32, a: i32, b: i32| result.push(RECT { left: x + l + 5, top: y + t + 5, right: x + a - 5, bottom: y + b - 5 });
    match k {
        1 => {
            for i in 0..3 {
                add(i * w / 3, 0, (i + 1) * w / 3, h)
            }
        }
        2 => {
            for j in 0..2 {
                for i in 0..2 {
                    add(i * w / 2, j * h / 2, (i + 1) * w / 2, (j + 1) * h / 2)
                }
            }
        }
        3 => {
            add(0, 0, 3 * w / 5, h);
            add(3 * w / 5, 0, w, h / 2);
            add(3 * w / 5, h / 2, w, h)
        }
        _ => {
            add(0, 0, w / 2, h);
            add(w / 2, 0, w, h)
        }
    }
    result
}
fn eligible(w: &Win) -> bool {
    (w.pid != std::process::id() || (cfg!(test) && w.exe == "SmoothPlacementTest.exe")) && wins::pid(HWND(w.hwnd as _)) == w.pid && !w.exe.is_empty() && !wins::hung(w.hwnd)
}
fn place(w: &Win, r: RECT, max: bool) -> bool {
    if !eligible(w) || r.right - r.left < 100 || r.bottom - r.top < 80 {
        return false;
    }
    wins::tile(w.hwnd, r, max)
}
pub fn action(op: u8, all: &[Win], monitor: isize, layout: i32) -> String {
    let file = crate::app::file("layouts.json");
    let Some(screen) = work(monitor) else { return "Monitor unavailable".into() };
    let windows = || all.iter().filter(|w| w.monitor == monitor && !w.minimized && eligible(w));
    match op {
        0 => {
            let n = windows().zip(zones(screen, layout)).filter(|(w, r)| place(w, *r, false)).count();
            format!("Arranged · {n}")
        }
        1 => {
            let items: Vec<_> = windows()
                .filter_map(|w| {
                    let r = bounds(w.hwnd)?;
                    let x = |p| (p - screen.left) as f64 / (screen.right - screen.left) as f64;
                    let y = |p| (p - screen.top) as f64 / (screen.bottom - screen.top) as f64;
                    Some(json!({"id":w.hwnd,"pid":w.pid,"exe":w.exe,"max":unsafe{IsZoomed(HWND(w.hwnd as _)).as_bool()},"box":[x(r.left),y(r.top),x(r.right),y(r.bottom)]}))
                })
                .collect();
            if items.is_empty() {
                return "No visible windows".into();
            }
            if store::save(&file, &items).is_ok() {
                format!("Saved · {}", items.len())
            } else {
                "Cannot save layout".into()
            }
        }
        _ => {
            let items: Vec<Value> = store::load(&file);
            if items.is_empty() {
                return "Save a layout first".into();
            }
            let mut used = HashSet::new();
            let mut n = 0;
            for item in &items {
                let Some(exe) = item["exe"].as_str() else { continue };
                let Some(w) = all
                    .iter()
                    .filter(|w| !used.contains(&w.hwnd) && w.exe.eq_ignore_ascii_case(exe) && eligible(w))
                    .max_by_key(|w| (Some(w.hwnd as i64) == item["id"].as_i64() && Some(w.pid as u64) == item["pid"].as_u64(), w.monitor == monitor))
                else {
                    continue;
                };
                let Ok([l, t, r, b]) = serde_json::from_value::<[f64; 4]>(item["box"].clone()) else { continue };
                let x = |p: f64| screen.left + (p.clamp(0., 1.) * (screen.right - screen.left) as f64).round() as i32;
                let y = |p: f64| screen.top + (p.clamp(0., 1.) * (screen.bottom - screen.top) as f64).round() as i32;
                if place(w, RECT { left: x(l), top: y(t), right: x(r), bottom: y(b) }, item["max"].as_bool() == Some(true)) {
                    used.insert(w.hwnd);
                    n += 1;
                }
            }
            format!("Restored · {n}/{}", items.len())
        }
    }
}
#[derive(Default)]
pub struct Drag {
    preview: Option<HWND>,
    target: Option<(isize, u32, RECT)>,
    first: Option<(isize, RECT)>,
    moving: bool,
}
impl Drop for Drag {
    fn drop(&mut self) {
        if let Some(h) = self.preview.take() {
            unsafe {
                let _ = DestroyWindow(h);
            }
        }
    }
}
impl Drag {
    fn hide(&mut self) {
        if let Some(h) = self.preview {
            unsafe {
                let _ = ShowWindow(h, SW_HIDE);
            }
        }
    }
    pub fn tick(&mut self, enabled: bool, k: i32, list: &[Win]) -> u64 {
        let key = |v: VIRTUAL_KEY| unsafe { GetAsyncKeyState(v.0 as i32) < 0 };
        let down = key(VK_LBUTTON);
        if !enabled || !down || !key(VK_SHIFT) || key(VK_ESCAPE) {
            if let Some((h, p, r)) = self.target.take() {
                self.hide();
                if enabled && !down && key(VK_SHIFT) && !key(VK_ESCAPE) && wins::foreground() == h {
                    if let Some(w) = list.iter().find(|w| w.hwnd == h && w.pid == p) {
                        place(w, r, false);
                    }
                }
            }
            self.first = None;
            self.moving = false;
            return if enabled { 80 } else { 900 };
        }
        let h = wins::foreground();
        let next = (|| unsafe {
            let w = list.iter().find(|w| w.hwnd == h && !w.minimized)?;
            let mut g = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..Default::default() };
            GetGUIThreadInfo(0, &mut g).ok()?;
            if g.hwndMoveSize.0 as isize != h || !g.flags.contains(GUI_INMOVESIZE) {
                return None;
            }
            let b = bounds(h)?;
            let (prev, r) = *self.first.get_or_insert((h, b));
            if h != prev || (b.right - b.left, b.bottom - b.top) != (r.right - r.left, r.bottom - r.top) {
                self.first = Some((h, b));
                self.moving = false;
                return None;
            }
            self.moving |= (r.left - b.left).abs() + (r.top - b.top).abs() > 2;
            if !self.moving {
                return None;
            }
            let (x, y) = util::cursor();
            let m = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
            let r = zones(work(m.0 as isize)?, k).into_iter().min_by_key(|r| (x - x.clamp(r.left, r.right)).abs() + (y - y.clamp(r.top, r.bottom)).abs())?;
            Some((h, w.pid, r))
        })();
        if next != self.target {
            self.target = next;
            if let Some((_, _, r)) = next {
                unsafe {
                    if self.preview.is_none() {
                        self.preview = CreateWindowExW(
                            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
                            w!("STATIC"),
                            w!(""),
                            WS_POPUP | WINDOW_STYLE(6),
                            0,
                            0,
                            1,
                            1,
                            None,
                            None,
                            None,
                            None,
                        )
                        .ok();
                    }
                    if let Some(win) = self.preview {
                        let _ = SetLayeredWindowAttributes(win, COLORREF(0), 70, LWA_ALPHA);
                        let _ = SetWindowPos(win, Some(HWND_TOPMOST), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOACTIVATE | SWP_SHOWWINDOW);
                    }
                }
            } else {
                self.hide();
            }
        }
        20
    }
}
#[test]
fn splits_do_not_overlap() {
    let r = RECT { left: -1921, top: -100, right: 0, bottom: 969 };
    for (i, n) in [2, 3, 4, 3].into_iter().enumerate() {
        let z = zones(r, i as i32);
        assert_eq!(z.len(), n);
        for (j, a) in z.iter().enumerate() {
            assert!(a.left >= r.left && a.right <= r.right && a.top >= r.top && a.bottom <= r.bottom);
            for b in &z[..j] {
                assert!(a.left >= b.right || a.right <= b.left || a.top >= b.bottom || a.bottom <= b.top);
            }
        }
    }
}

#[test]
#[ignore = "Two temporary Windows test windows with isolated SMOOTH_HOME"]
fn layout_smoke() {
    assert!(std::env::var_os("SMOOTH_HOME").is_some());
    let mut list = vec![];
    unsafe {
        for x in [65, 530] {
            let h = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, w!("STATIC"), w!("Smooth layout test"), WS_POPUP, x, 166, 355, 219, None, None, None, None).unwrap();
            let hwnd = h.0 as isize;
            list.push(Win { hwnd, exe: "SmoothPlacementTest.exe".into(), pid: std::process::id(), monitor: wins::monitor_of(hwnd), title: String::new(), aumid: String::new(), minimized: false });
        }
        let m = list[0].monitor;
        let initial = bounds(list[0].hwnd);
        assert_eq!(action(1, &list, m, 0), "Saved · 2");
        assert_eq!(action(0, &list, m, 0), "Arranged · 2");
        assert_ne!(bounds(list[0].hwnd), initial);
        assert_eq!(action(2, &list, m, 0), "Restored · 2/2");
        assert_eq!(bounds(list[0].hwnd), initial);
        for w in list {
            let _ = DestroyWindow(HWND(w.hwnd as _));
        }
    }
}
