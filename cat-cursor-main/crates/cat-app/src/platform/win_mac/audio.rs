use super::volume::Direction;
use cat_core::{CatAction, CatCoat, RenderState};
use std::ptr::null;

#[link(name = "winmm")]
unsafe extern "system" {
    fn PlaySoundW(sound: *const u16, module: *mut std::ffi::c_void, flags: u32) -> i32;
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Sound {
    Up,
    Down,
    Paw,
    StrongPaw,
    Meow,
    Drag,
    Purr,
    Fall,
    Bubble(bool),
}

impl Sound {
    fn sample(self, value: i16, volume: u8) -> u16 {
        let gain = if self == Self::StrongPaw { 160 } else { 100 };
        (value as i32 * volume as i32 * gain / 10000).clamp(-32768, 32767) as i16 as u16
    }
    fn wav(self) -> &'static [u8] {
        match self {
            Self::Up => include_bytes!("sounds/up.wav"),
            Self::Down => include_bytes!("sounds/down.wav"),
            Self::Paw | Self::StrongPaw => include_bytes!("sounds/paw.wav"),
            Self::Meow => include_bytes!("sounds/meow.wav"),
            Self::Drag => include_bytes!("sounds/drag.wav"),
            Self::Purr => include_bytes!("sounds/purr.wav"),
            Self::Fall => include_bytes!("sounds/fall.wav"),
            Self::Bubble(deep) => bubble(deep),
        }
    }
}

// Short, damped air bubble pops. The secondary gesture releases a cluster.
fn bubble(deep: bool) -> &'static [u8] {
    use std::sync::OnceLock;
    static V: [OnceLock<Vec<u8>>; 2] = [OnceLock::new(), OnceLock::new()];
    V[deep as usize].get_or_init(|| {
        let rate = 22050u32;
        let len = if deep { 6200u32 } else { 2800u32 };
        let mut v = b"RIFF".to_vec();
        v.extend((36 + len * 2).to_le_bytes());
        v.extend(b"WAVEfmt ");
        v.extend(16u32.to_le_bytes());
        v.extend([1, 0, 1, 0]);
        v.extend(rate.to_le_bytes());
        v.extend((rate * 2).to_le_bytes());
        v.extend([2, 0, 16, 0]);
        v.extend(b"data");
        v.extend((len * 2).to_le_bytes());
        let pops: &[(f32, f32)] = if deep {
            &[(0., 420.), (0.067, 670.), (0.145, 520.)]
        } else {
            &[(0., 820.)]
        };
        for i in 0..len {
            let t = i as f32 / rate as f32;
            let mut y = 0.;
            for &(at, f) in pops {
                let age = t - at;
                if age >= 0. {
                    let env = (1. - (-920. * age).exp()) * (-54. * age).exp();
                    y += env * (std::f32::consts::TAU * f * age * (1. + 4.1 * age)).sin();
                }
            }
            v.extend(((y * 11500.) as i16).to_le_bytes());
        }
        v
    })
}
type Cue = Option<(Sound, CatCoat, u8)>;
struct Worker {
    sender: crossbeam_channel::Sender<Cue>,
    pending: crossbeam_channel::Receiver<Cue>,
}
impl Worker {
    fn new() -> Option<Self> {
        let (sender, rx) = crossbeam_channel::bounded::<Cue>(1);
        let pending = rx.clone();
        std::thread::Builder::new()
            .name("Pet sound".into())
            .spawn(move || {
                let mut player = Player::default();
                while let Ok(msg) = rx.recv() {
                    if let Some((sound, coat, volume)) = msg {
                        player.volume = volume;
                        player.play(sound, coat);
                    } else {
                        player.stop();
                    }
                }
            })
            .ok()?;
        Some(Self { sender, pending })
    }
    fn replace(&self, msg: Cue) {
        let _ = self.pending.try_recv();
        let _ = self.sender.try_send(msg);
    }
}
#[derive(Default)]
struct Player {
    honks: [usize; 2],
    volume: u8,
    current: Option<Sound>,
    buffer: Vec<u16>,
}
pub struct Audio {
    worker: Option<Worker>,
    volume: u8,
    current: Option<Sound>,
    previous: CatAction,
    age: f32,
    time: f32,
}
impl Default for Audio {
    fn default() -> Self {
        Self {
            worker: None,
            volume: 50,
            current: None,

            previous: CatAction::Idle,
            age: 2.,
            time: 0.,
        }
    }
}
impl Player {
    fn stop(&mut self) {
        if self.current.take().is_some() {
            unsafe {
                PlaySoundW(null(), std::ptr::null_mut(), 0);
            }
        }
    }
}
impl Audio {
    fn stop(&mut self) {
        if self.current.take().is_some()
            && let Some(w) = &self.worker
        {
            w.replace(None);
        }
    }
    fn play(&mut self, s: Sound, coat: CatCoat) {
        if self.volume == 0 {
            return;
        }
        if self.worker.is_none() {
            self.worker = Worker::new();
        }
        if let Some(w) = &self.worker {
            w.replace(Some((s, coat, self.volume)));
            self.current = Some(s);
        }
    }
    pub fn volume(&mut self, v: u8) -> Direction {
        self.stop();
        let prev = self.volume;
        self.volume = v.min(100);
        if self.volume == 0 {
            Direction::Silent
        } else if self.volume < prev {
            Direction::Down
        } else {
            Direction::Up
        }
    }
}
impl Player {
    fn play(&mut self, s: Sound, coat: CatCoat) {
        self.stop();
        if self.volume == 0 {
            return;
        }
        // Scale only the signed 16-bit PCM samples. Keep the original rate.
        let data: &[u8] = if s == Sound::Fall && coat == CatCoat::Goose {
            let files: &[&[u8]] = &[
                include_bytes!("sounds/crash0.wav"),
                include_bytes!("sounds/crash1.wav"),
                include_bytes!("sounds/crash2.wav"),
            ];
            let ticks = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            files[((ticks ^ (ticks >> 7)) % 3) as usize]
        } else if matches!(s, Sound::Meow | Sound::Up | Sound::Down) {
            match (coat, s != Sound::Down) {
                (CatCoat::Dog, false) => include_bytes!("sounds/dog0.wav"),
                (CatCoat::Dog, true) => include_bytes!("sounds/dog1.wav"),
                (CatCoat::Hamster, false) => include_bytes!("sounds/hamster0.wav"),
                (CatCoat::Hamster, true) => include_bytes!("sounds/hamster1.wav"),
                (CatCoat::Rabbit, false) => include_bytes!("sounds/rabbit0.wav"),
                (CatCoat::Rabbit, true) => include_bytes!("sounds/rabbit1.wav"),
                (CatCoat::Goose, up) => {
                    let sounds: &[&[u8]] = if up {
                        &[
                            include_bytes!("sounds/goose_honk_b_01.wav"),
                            include_bytes!("sounds/goose_honk_b_06.wav"),
                            include_bytes!("sounds/goose_honk_b_05.wav"),
                        ]
                    } else {
                        &[
                            include_bytes!("sounds/goose_honk_b_02.wav"),
                            include_bytes!("sounds/goose_honk_b_03.wav"),
                        ]
                    };
                    let index = &mut self.honks[up as usize];
                    let wav = sounds[*index];
                    *index = (*index + 1) % sounds.len();
                    wav
                }
                _ => s.wav(),
            }
        } else {
            s.wav()
        };
        let pcm_end = 44 + u32::from_le_bytes(data[40..44].try_into().unwrap()) as usize;
        self.buffer.clear();
        for (i, p) in data.chunks_exact(2).enumerate() {
            let v = i16::from_le_bytes([p[0], p[1]]);
            self.buffer.push(if i < 22 || i * 2 >= pcm_end {
                v as u16
            } else {
                s.sample(v, self.volume)
            });
        }
        // SND_MEMORY | SND_NODEFAULT | SND_ASYNC
        if unsafe { PlaySoundW(self.buffer.as_ptr(), std::ptr::null_mut(), 7) } != 0 {
            self.current = Some(s);
        }
    }
}
impl Audio {
    pub fn aquatic(&mut self, deep: bool) {
        self.play(Sound::Bubble(deep), CatCoat::Dog);
    }
    pub fn quiet(&mut self) {
        self.stop();
    }
    fn cue(&mut self, s: &RenderState) -> Option<Sound> {
        use CatAction::*;
        let age = s.click_ripple.map_or(2., |(_, p)| p);
        let hit = age < self.age;
        let changed = self.previous != s.action || (s.action == Meow && s.anim_time < self.time);

        self.age = age;
        self.time = s.anim_time;
        self.previous = s.action;
        if !s.show_cat || !s.has_cursor {
            return None;
        }
        if s.coat == CatCoat::Goose && s.action == SpinFall {
            return changed.then_some(Sound::Fall);
        }
        if hit {
            return Some(if s.action == PawBoth && s.coat == CatCoat::Goose {
                Sound::StrongPaw
            } else if s.action == PawBoth {
                Sound::Meow
            } else {
                Sound::Paw
            });
        }
        if !changed {
            return None;
        }
        match s.action {
            Stretch => Some(Sound::Drag),
            Roll => None,
            Sleep | Purr360 if !s.coat.companion() => Some(Sound::Purr),
            SpinFall => Some(Sound::Fall),
            Meow => Some(Sound::Meow),
            _ => None,
        }
    }
    pub fn update(&mut self, s: &RenderState, direction: Option<Direction>) {
        let cue = self.cue(s);
        if !s.show_cat
            || (self.current == Some(Sound::Purr)
                && !matches!(
                    s.action,
                    CatAction::Sleep | CatAction::LieDown | CatAction::Purr360
                ))
        {
            self.stop();
        }
        if !s.show_cat {
            return;
        }
        if let Some(d) = direction {
            // A sleeping cat purrs instead of meowing.
            let asleep =
                !s.coat.companion() && matches!(s.action, CatAction::Sleep | CatAction::LieDown);
            match d {
                Direction::Up | Direction::Down if asleep => self.play(Sound::Purr, s.coat),
                Direction::Up => self.play(Sound::Up, s.coat),
                Direction::Down => self.play(Sound::Down, s.coat),
                Direction::Silent => self.stop(),
            }
            return;
        }
        if let Some(sound) = cue {
            self.play(sound, s.coat);
        }
    }
}
impl Drop for Player {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn goose_crash_once_at_v2_start() {
        let mut a = Audio::default();
        let mut s = cat_core::CatWorld::new(Default::default()).snapshot();
        s.coat = CatCoat::Goose;
        s.show_cat = true;
        s.has_cursor = true;
        s.action = CatAction::SpinFall;
        for t in [0., 0.435, 0.56, 0.58, 0.65, 0.85] {
            s.action_progress = t;
            assert_eq!(a.cue(&s), if t == 0. { Some(Sound::Fall) } else { None });
        }
    }
    #[test]
    fn goose_middle_uses_stronger_click() {
        let mut audio = Audio::default();
        let mut s = cat_core::CatWorld::new(Default::default()).snapshot();
        s.coat = CatCoat::Goose;
        s.action = CatAction::PawBoth;
        s.has_cursor = true;
        s.show_cat = true;
        s.click_ripple = Some(((1., 1.), 0.));
        assert_eq!(audio.cue(&s), Some(Sound::StrongPaw));
        assert_eq!(audio.cue(&s), None);
        assert_eq!(Sound::StrongPaw.wav(), Sound::Paw.wav());
        assert_eq!(Sound::StrongPaw.sample(1000, 50), 800);
        assert_eq!(Sound::Paw.sample(1000, 50), 500);
        assert_eq!(Sound::StrongPaw.sample(30000, 100), 32767);
        assert_eq!(Sound::StrongPaw.sample(-2000, 0), 0);
    }
    #[test]
    fn bubble_samples_have_complete_pcm_headers() {
        for deep in [true, false] {
            let data = bubble(deep);
            assert_eq!(&data[..4], b"RIFF");
            assert_eq!(
                u32::from_le_bytes(data[40..44].try_into().unwrap()) as usize,
                data.len() - 44
            );
            assert!(data[44..].iter().any(|v| *v != 0));
        }
    }
    #[test]
    fn volume_variants() {
        let mut a = Audio::default();
        assert_eq!(a.volume(75), Direction::Up);
        assert_eq!(a.volume(25), Direction::Down);
        assert_eq!(a.volume(0), Direction::Silent);
        assert_ne!(Sound::Up.wav(), Sound::Down.wav());
    }
    #[test]
    fn wheel_roll_is_silent_but_drag_still_plays() {
        use cat_core::{CatCoat, CatWorld, GlobalInput};
        for coat in CatCoat::ALL {
            for (delta_x, delta_y) in [(0., 120.), (0., -120.), (120., 0.), (-120., 0.)] {
                let mut world = CatWorld::new(Default::default());
                world.coat = coat;
                let mut audio = Audio::default();
                world.push_input(GlobalInput::PointerMove { x: 300., y: 300. });
                world.step(0.016);
                world.push_input(GlobalInput::Scroll { delta_x, delta_y });
                world.step(0.016);
                let mut state = world.snapshot();
                assert!(state.has_cursor && state.show_cat);
                assert_eq!(state.action, CatAction::Roll);
                assert_eq!(audio.cue(&state), None);
                state.action = CatAction::Stretch;
                assert_eq!(audio.cue(&state), Some(Sound::Drag));
            }
        }
    }
    #[test]
    fn one_sound_per_impact() {
        let mut a = Audio::default();
        let mut s = cat_core::CatWorld::new(Default::default()).snapshot();
        s.has_cursor = true;
        s.show_cat = true;
        s.action = CatAction::PawLeft;
        assert_eq!(a.cue(&s), None);
        s.click_ripple = Some(((1., 1.), 0.));
        assert_eq!(a.cue(&s), Some(Sound::Paw));
        s.click_ripple = Some(((1., 1.), 0.3));
        assert_eq!(a.cue(&s), None);
        s.action = CatAction::PawBoth;
        s.click_ripple = Some(((1., 1.), 0.));
        assert_eq!(a.cue(&s), Some(Sound::Meow));
    }
}
