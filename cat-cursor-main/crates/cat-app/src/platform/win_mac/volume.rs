//! Observe the default playback endpoint without changing its level or intercepting keys.
use crossbeam_channel::{Receiver, unbounded};
use std::time::{Duration, Instant};
use windows::Win32::{
    Media::Audio::{
        Endpoints::IAudioEndpointVolume, IMMDeviceEnumerator, MMDeviceEnumerator, eConsole, eRender,
    },
    System::Com::{
        CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
        CoUninitialize,
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Silent,
}

#[derive(Default)]
struct Changes {
    last: Option<u16>,
    pending: Option<(Instant, Direction)>,
}
impl Changes {
    fn reset(&mut self) {
        *self = Self::default();
    }
    fn observe(&mut self, level: u16, now: Instant) -> Option<Direction> {
        if let Some(prev) = self.last.replace(level)
            && prev != level
        {
            let dir = if level == 0 {
                Direction::Silent
            } else if level > prev {
                Direction::Up
            } else {
                Direction::Down
            };
            self.pending = Some((now, dir));
        }
        if let Some((t, d)) = self.pending
            && now.duration_since(t) >= Duration::from_millis(155)
        {
            self.pending = None;
            return Some(d);
        }
        None
    }
}

fn device(en: &IMMDeviceEnumerator) -> windows::core::Result<(String, IAudioEndpointVolume)> {
    unsafe {
        let d = en.GetDefaultAudioEndpoint(eRender, eConsole)?;
        let id = d.GetId()?;
        let name = id.to_string();
        CoTaskMemFree(Some(id.0.cast()));
        Ok((name?, d.Activate(CLSCTX_ALL, None)?))
    }
}
fn level(ep: &IAudioEndpointVolume) -> windows::core::Result<u16> {
    unsafe {
        if ep.GetMute()?.as_bool() {
            return Ok(0);
        }
        Ok((ep.GetMasterVolumeLevelScalar()?.clamp(0., 1.) * 1000.).round() as u16)
    }
}

#[derive(Default)]
struct Burst {
    last:Option<u16>,
    next:Option<Instant>,
    pending:Option<Direction>,
}
impl Burst {
    fn observe(&mut self,level:u16,now:Instant)->Option<Direction>{
        if let Some(old)=self.last.replace(level) && old!=level {
            if level==0 {
                self.pending=None;
                self.next=None;
                return Some(Direction::Silent);
            }
            self.pending=Some(if level>old {Direction::Up} else {Direction::Down});
        }
        if self.next.is_some_and(|n|now<n){return None;}
        let d=self.pending.take()?;
        self.next=Some(now+Duration::from_millis(185));
        Some(d)
    }
}
pub struct Monitor {
    rapid: Receiver<Direction>,
    pub rx: Receiver<Direction>,
    _stop: crossbeam_channel::Sender<()>,
}
impl Monitor {
    pub fn poll(&self,goose:bool)->Option<Direction>{
        let normal=self.rx.try_iter().last();
        let fast=self.rapid.try_iter().last();
        if goose {fast} else {normal}
    }
    pub fn start() -> Self {
        let (fast_tx,rapid)=unbounded();
        let (tx, rx) = unbounded();
        let (stop, wait) = unbounded();
        let _ = std::thread::Builder::new()
            .name("volume-observer".into())
            .spawn(move || {
                if unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_err() {
                    return;
                }
                {
                    let mut en: Option<IMMDeviceEnumerator> = None;
                    let mut active: Option<(String, IAudioEndpointVolume)> = None;
                    let mut next = Instant::now();
                    let mut filter = Changes::default();
                    let mut burst=Burst::default();
                    loop {
                        let now = Instant::now();
                        if now >= next {
                            if en.is_none() {
                                en = unsafe {
                                    CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                                }
                                .ok();
                            }
                            let found = en.as_ref().and_then(|e| device(e).ok());
                            if found.as_ref().map(|v| &v.0) != active.as_ref().map(|v| &v.0) {
                                filter.reset();burst=Burst::default();
                                tracing::info!(
                                    available = found.is_some(),
                                    "Playback endpoint changed"
                                );
                            }
                            active = found;
                            if active.is_none() {
                                en = None;
                            }
                            next = now + Duration::from_secs(2);
                        }
                        if let Some((_, ep)) = &active {
                            match level(ep) {
                                Ok(v) => {
                                    if let Some(d)=burst.observe(v,now) && fast_tx.send(d).is_err(){break;}
                                    if let Some(d) = filter.observe(v, now)
                                        && tx.send(d).is_err()
                                    {
                                        break;
                                    }
                                }
                                Err(_) => {
                                    active = None;
                                    filter.reset();burst=Burst::default();
                                }
                            }
                        }
                        let interval = if active.is_some() { 80 } else { 500 };
                        if !matches!(
                            wait.recv_timeout(Duration::from_millis(interval)),
                            Err(crossbeam_channel::RecvTimeoutError::Timeout)
                        ) {
                            break;
                        }
                    }
                }
                unsafe {
                    CoUninitialize();
                }
            });
        Self { rx, rapid, _stop: stop }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn goose_repeats_without_waiting_for_release(){
        let mut c=Burst::default();
        let t=Instant::now();
        let mut sample=|ms,v|c.observe(v,t+Duration::from_millis(ms));
        assert_eq!(sample(0,100),None);
        assert_eq!(sample(80,110),Some(Direction::Up));
        assert_eq!(sample(160,120),None);
        assert_eq!(sample(240,130),None);
        assert_eq!(sample(320,140),Some(Direction::Up));
        assert_eq!(sample(400,130),None);
        assert_eq!(sample(560,130),Some(Direction::Down));
        assert_eq!(sample(640,0),Some(Direction::Silent));
        assert_eq!(sample(900,0),None);
    }
    #[test]
    fn repeated_changes_emit_once_and_reverse() {
        let mut c = Changes::default();
        let t = Instant::now();
        let mut sample = |ms, v| c.observe(v, t + Duration::from_millis(ms));
        for (ms, v) in [(0, 100), (80, 120), (160, 140), (240, 160), (320, 160)] {
            assert_eq!(sample(ms, v), None);
        }
        assert_eq!(sample(400, 160), Some(Direction::Up));
        assert_eq!(sample(480, 160), None);
        assert_eq!(sample(560, 120), None);
        assert_eq!(sample(720, 120), Some(Direction::Down));
    }
    #[test]
    fn silence_and_new_device() {
        let mut c = Changes::default();
        let t = Instant::now();
        c.observe(600, t);
        c.observe(0, t);
        assert_eq!(
            c.observe(0, t + Duration::from_millis(200)),
            Some(Direction::Silent)
        );
        c.reset();
        assert_eq!(c.observe(800, t + Duration::from_secs(1)), None);
        assert_eq!(c.observe(800, t + Duration::from_secs(2)), None);
    }
}
