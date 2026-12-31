//! Keep COM elements on a worker for the lifetime of one Alt+Tab gesture.
use crate::jobs::{Link, Msg};
use smooth_platform::{util, wins};
use std::sync::{
    atomic::{AtomicU64, Ordering},
    mpsc, Arc,
};
use windows::Win32::{
    Foundation::HWND,
    System::{Com::*, Variant::VARIANT},
    UI::Accessibility::*,
};

static CURRENT: AtomicU64 = AtomicU64::new(0);
#[cfg(test)]
#[test]
#[ignore = "Requires a disposable two-tab Windows fixture with a message pump"]
fn accessible_tab_fixture() {
    let h = std::env::var("SMOOTHPET_TEST_HWND").unwrap().parse::<isize>().unwrap();
    let pid = wins::pid(HWND(h as _));
    let (link, rx) = Link::new(0);
    let token = scan(link, vec![(h, pid)]);
    let Msg::Tabs(got, rows) = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap() else { panic!() };
    assert_eq!(token, got);
    assert_eq!(rows.iter().map(|x| x.title.as_str()).collect::<Vec<_>>(), ["Reef One", "Reef Two"]);
    assert!(rows[0].selected);
    rows[1].clone().activate();
    std::thread::sleep(std::time::Duration::from_secs(3));
    let (link, rx) = Link::new(0);
    scan(link, vec![(h, pid)]);
    let Msg::Tabs(_, rows) = rx.recv_timeout(std::time::Duration::from_secs(5)).unwrap() else { panic!() };
    assert!(rows[1].selected);
}
static BUSY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
#[derive(Clone, Debug)]
pub struct Tab {
    pub parent: isize,
    pub title: String,
    pub index: usize,
    pub selected: bool,
    pub tx: Arc<mpsc::Sender<usize>>,
}
impl Tab {
    pub fn activate(self) {
        wins::activate(self.parent);
        let sent=self.tx.send(self.index);
        #[cfg(test)] assert!(sent.is_ok());
        let _=sent;
    }
}
pub fn cancel() {
    CURRENT.fetch_add(1, Ordering::Relaxed);
}
pub fn scan(link: Link, windows: Vec<(isize, u32)>) -> u64 {
    let token = CURRENT.fetch_add(1, Ordering::Relaxed) + 1;
    if BUSY.swap(true, Ordering::AcqRel) {
        return token;
    }
    util::thread("accessible tabs", move || {
        let (tx, rx) = mpsc::channel();
        let tx = Arc::new(tx);
        let mut targets = vec![];
        unsafe {
            let Ok(u) = CoCreateInstance::<_, IUIAutomation>(&CUIAutomation, None, CLSCTX_INPROC_SERVER) else {
                BUSY.store(false, Ordering::Release);
                return;
            };
            // Keep the automation client alive until the selection is applied.
            {
                if let Ok(cond) = u.CreatePropertyCondition(UIA_ControlTypePropertyId, &VARIANT::from(UIA_TabItemControlTypeId.0)) {
                    for (h, pid) in windows {
                        if CURRENT.load(Ordering::Relaxed) != token {
                            break;
                        }
                        let hwnd = HWND(h as _);
                        if wins::pid(hwnd) != pid {
                            continue;
                        }
                        let Ok(root) = u.ElementFromHandle(hwnd) else { continue };
                        let Ok(list) = root.FindAll(TreeScope_Descendants, &cond) else { continue };
                        let mut tabs = vec![];
                        for j in 0..list.Length().unwrap_or(0) {
                            if CURRENT.load(Ordering::Relaxed) != token {
                                break;
                            }
                            let Ok(el) = list.GetElement(j) else { continue };
                            let Ok(p) = el.GetCurrentPatternAs::<IUIAutomationSelectionItemPattern>(UIA_SelectionItemPatternId) else { continue };
                            let Ok(name) = el.CurrentName() else { continue };
                            let title = name.to_string();
                            if title.trim().is_empty() {
                                continue;
                            }
                            tabs.push(Tab { parent: h, title, index: targets.len(), selected: p.CurrentIsSelected().unwrap_or_default().as_bool(), tx: tx.clone() });
                            targets.push((h, pid, p, el));
                        }
                        if !tabs.is_empty() {
                            link.send(Msg::Tabs(token, tabs));
                        }
                    }
                }
            }
            BUSY.store(false, Ordering::Release);
            drop(tx);
            if let Ok(index) = rx.recv() {
                if let Some((h, pid, p, el)) = targets.get(index) {
                    // SelectionItem is bound to this tab. Foreground activation may still be pending.
                    if wins::pid(HWND(*h as _)) == *pid {
                        {
                            #[cfg(test)] eprintln!("selecting {index}");
                            let result = p.Select();
                            #[cfg(test)]
                            eprintln!("tab {index} select {result:?}");
                            let _ = result;
                            std::thread::sleep(std::time::Duration::from_millis(40));
                            if p.CurrentIsSelected().is_ok_and(|v| !v.as_bool()) {
                                if let Ok(legacy) = el.GetCurrentPatternAs::<IUIAutomationLegacyIAccessiblePattern>(UIA_LegacyIAccessiblePatternId) {
                                    let _ = legacy.Select(2);
                                }
                                if p.CurrentIsSelected().is_ok_and(|v| !v.as_bool()) {
                                    if let Ok(invoke) = el.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId) {
                                        let _ = invoke.Invoke();
                                    } else {
                                        let _ = el.SetFocus();
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    });
    token
}
