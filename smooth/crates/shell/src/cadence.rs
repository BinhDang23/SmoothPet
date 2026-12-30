//! Wake the message pump accurately without changing global timer resolution.
//! GetMessageW still services composition commits. A single waitable timer
//! posts WM_NULL for short deadlines. SetTimer remains the fallback.
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};
use windows::core::PCWSTR;
use windows::Win32::{
    Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0},
    System::Threading::*,
};
pub const FRAME: Duration = Duration::from_nanos(16_666_667);
pub fn advance(due: Instant, now: Instant, step: Duration) -> (Instant, u32) {
    let late = now.saturating_duration_since(due);
    let count = 1 + (late.as_nanos() / step.as_nanos()).min(6) as u32;
    let next = due + step * count;
    (if next <= now { now + step } else { next }, count)
}
pub struct Alarm {
    handle: HANDLE,
    stop: Arc<AtomicBool>,
    worker: Option<thread::JoinHandle<()>>,
}
impl Alarm {
    pub fn new(host: isize) -> Option<Self> {
        let handle = unsafe { CreateWaitableTimerExW(None, PCWSTR::null(), CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS.0) }.ok()?;
        let raw = handle.0 as usize;
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let worker = thread::Builder::new().name("Smooth frame clock".into()).spawn(move || {
            let h = HANDLE(raw as _);
            while unsafe { WaitForSingleObject(h, INFINITE) } == WAIT_OBJECT_0 {
                if flag.load(Ordering::Acquire) {
                    break;
                }
                crate::win::nudge(host);
            }
        });
        match worker {
            Ok(t) => Some(Self { handle, stop, worker: Some(t) }),
            Err(_) => {
                unsafe {
                    let _ = CloseHandle(handle);
                }
                None
            }
        }
    }
    pub fn arm(&self, delay: Duration) -> bool {
        let time = -(delay.as_nanos().div_ceil(100).clamp(1, i64::MAX as u128) as i64);
        unsafe { SetWaitableTimer(self.handle, &time, 0, None, None, false).is_ok() }
    }
}
impl Drop for Alarm {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if self.arm(Duration::ZERO) {
            if let Some(worker) = self.worker.take() {
                let _ = worker.join();
            }
            unsafe {
                let _ = CloseHandle(self.handle);
            }
        }
    }
}
#[test]
fn jitter_and_suspend() {
    let t = Instant::now();
    assert_eq!(advance(t, t + Duration::from_millis(5), FRAME), (t + FRAME, 1));
    assert_eq!(advance(t, t + FRAME * 2, FRAME), (t + FRAME * 3, 3));
    let resume = t + Duration::from_secs(60);
    assert_eq!(advance(t, resume, FRAME), (resume + FRAME, 7));
}
#[test]
#[ignore = "Windows desktop frame pacing measurement"]
fn bench_pet() {
    use crate::ui::tests::{screen, state, Easel};
    use windows::core::w;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::*;
    let e = Easel::new();
    let mut st = state();
    let host = unsafe { CreateWindowExW(WS_EX_TOOLWINDOW, w!("STATIC"), w!("Frame test"), WS_POPUP, 0, 0, 1, 1, None, None, None, None) }.unwrap();
    let alarm = Alarm::new(host.0 as isize).unwrap();
    let mut costs = vec![];
    let mut stamps = vec![];
    let ctx = screen(1080.);
    let mut due = Instant::now() + FRAME;
    for _ in 0..190 {
        while Instant::now() < due {
            assert!(alarm.arm(due.saturating_duration_since(Instant::now())));
            unsafe {
                let mut m = MSG::default();
                assert!(GetMessageW(&mut m, Some(HWND(host.0)), WM_NULL, WM_NULL).as_bool());
                DispatchMessageW(&m);
            }
        }
        let t = Instant::now();
        let (next, count) = advance(due, t, FRAME);
        due = next;
        stamps.push(t);
        st.pet.animate(&st.cfg.studio, false, count);
        e.draw(&st, ctx, (240., 40.), |ui| crate::views::bar::draw(ui, smooth_core::config::Island::Pet));
        costs.push(t.elapsed().as_micros());
    }
    drop(alarm);
    unsafe {
        let _ = DestroyWindow(host);
    }
    let mut gaps: Vec<_> = stamps[9..].windows(2).map(|p| (p[1] - p[0]).as_micros()).collect();
    gaps.sort_unstable();
    costs.drain(..10);
    costs.sort_unstable();
    println!(
        "Smooth Pet offscreen, 180 intervals: {:.2} fps, interval p50 {} us, p95 {} us, max {} us, draw p95 {} us",
        180. / (stamps[189] - stamps[9]).as_secs_f64(),
        gaps[90],
        gaps[171],
        gaps[179],
        costs[171]
    );
}
