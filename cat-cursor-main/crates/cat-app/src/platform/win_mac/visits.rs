//! Coordinates are provided by the shell in physical pixels.
//! Animate a copy of RenderState so a trip never steers the real pointer.
use cat_core::{CatAction::*, RenderState};
use std::time::{Duration, Instant};
type Point = (f32, f32);
#[derive(Default)]
pub(super) struct Visits {
    pub adaptive: bool,
    pub enabled: bool,
    limits: i32,
    last: Option<Instant>,
    cursor: Option<Point>,
    window: Option<Point>,
    island: Option<Point>,
    dock: Option<Point>,
    start: Option<(Instant, Point, Point, i32)>,
    invited: bool,
    decided: bool,
    sleeping_since: Option<Instant>,
    extra: [Option<Point>; 2],
    current: Option<Point>,
    greeted: bool,
    manual: Option<Instant>,
    away: Option<(Point, Instant)>,
}
fn mix(a: Point, b: Point, t: f32) -> Point {
    let u = t.clamp(0., 1.);
    let u = u * u * (3. - 2. * u);
    (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u)
}
impl Visits {
    pub fn scene(&mut self, s: &str, origin: Point, dpi: f32) {
        let v: Vec<i32> = s
            .split_whitespace()
            .filter_map(|p| p.parse().ok())
            .collect();
        if v.len() != 11 && v.len() != 7 {
            return;
        }
        let point = |i: usize| {
            (v[i] != i32::MIN).then_some((
                v[i] as f32 / dpi - origin.0,
                v[i + 1] as f32 / dpi - origin.1,
            ))
        };
        self.limits = v[0];
        self.window = point(1);
        self.dock = point(3);
        self.island = point(5);
        self.extra = if v.len() == 11 {
            [point(7), point(9)]
        } else {
            [None, None]
        };
    }
    pub fn game_limited(&self) -> bool {
        self.adaptive && self.limits==2
    }
    pub fn pace(&self, fps: f64) -> f64 {
        if !self.adaptive {
            return fps;
        }
        if self.limits == 2 {
            return 15.;
        }
        if self
            .last
            .is_some_and(|i| i.elapsed() < Duration::from_secs(2))
            || self.away.is_some()
        {
            return 60.;
        }
        if self.start.is_some() {
            return if self.limits == 1 { 30. } else { 60. };
        }
        if self
            .last
            .is_some_and(|i| i.elapsed() > Duration::from_secs(6))
        {
            return 15.;
        }
        if self.limits == 1 { 30. } else { fps }
    }
    pub fn invite(&mut self) {
        self.invited = true;
        self.start = None;
        self.manual = Some(Instant::now());
    }
    pub fn input(&mut self, p: Point, clicked: bool) {
        if self.cursor.replace(p) != Some(p) || clicked {
            self.last = Some(Instant::now());
            self.decided = false;
            self.sleeping_since = None;
            if self
                .manual
                .is_none_or(|t| t.elapsed() > Duration::from_millis(4800))
            {
                self.invited = false;
                if let Some((_, _, to, _)) = self.start.take() {
                    self.away = Some((self.current.unwrap_or(to), Instant::now()));
                }
            }
        }
    }
    pub fn update(
        &mut self,
        s: &mut RenderState,
        viewport: Point,
        scale: f32,
        now: Instant,
    ) -> bool {
        if !s.show_cat || !s.has_cursor || self.limits == 2 || (!self.enabled && !self.invited) {
            self.start = None;
            self.away = None;
            return false;
        }
        let k = scale.min(0.82);
        let valid =
            |p: &Point| p.0 >= 0. && p.0 < viewport.0 && p.1 >= 100. * k && p.1 < viewport.1;
        let targets = [
            self.window.filter(valid),
            self.dock.filter(valid),
            self.island.filter(valid),
            self.extra[0].filter(valid),
            self.extra[1].filter(valid),
        ];
        // A previous scene may still be queued when a hidden bar is revealed.
        // Wait for the island coordinates instead of travelling to a different target.
        if self.invited && targets[2].is_none() {
            self.start = None;
            if self
                .manual
                .is_some_and(|t| t.elapsed() > Duration::from_secs(2))
            {
                self.invited = false;
            }
            return false;
        }
        if let Some((p, t)) = self.away {
            let time = now.saturating_duration_since(t).as_secs_f32();
            if time < 0.28 {
                s.cat_pos = mix(p, s.cat_pos, time / 0.28);
                return true;
            }
            self.away = None;
        }
        if self.start.is_none() {
            if !self.invited
                && (self.last.is_none_or(|i| i.elapsed().as_secs() < 6) || s.action == Stretch)
            {
                return false;
            }
            if self.decided && !self.invited {
                s.action = Sleep;
                s.gait = Sleep;
                s.ground_speed = 0.;
                s.anim_time = now
                    .saturating_duration_since(*self.sleeping_since.get_or_insert(now))
                    .as_secs_f32();
                s.action_progress = (s.anim_time / 3.6).fract();
                return false;
            }
            let random = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .subsec_nanos()
                / 101;
            self.decided = true;
            if !self.invited && random % 4 == 0 {
                s.action = Sleep;
                s.gait = Sleep;
                return false;
            }
            let kind = if self.invited || random % 3 == 0 {
                2
            } else {
                (random % 5) as i32
            };
            let Some((kind, p)) = (0..5).find_map(|i| {
                let n = (i + kind) % 5;
                Some((n, targets[n as usize]?))
            }) else {
                return false;
            };
            self.greeted = false;
            self.start = Some((now, s.cat_pos, p, kind));
        }
        let (start, from, dest, kind) = self.start.unwrap();
        let t = now.saturating_duration_since(start).as_secs_f32();
        let limit = if self.invited { 4.8 } else { 8.5 };
        if t >= limit
            || targets[kind as usize]
                .is_none_or(|p| (p.0 - dest.0).abs() + (p.1 - dest.1).abs() > 64.)
        {
            self.decided = true;
            self.invited = false;
            self.start = None;
            s.cat_pos = self.current.unwrap_or(dest);
            self.away = Some((s.cat_pos, now));
            return true;
        }
        let edge = (dest.0, dest.1);
        let mut pos = mix(from, edge, t / 1.35);
        if kind == 0 {
            let base = (dest.0, (dest.1 + 250. * k).min(viewport.1 - 26. * k));
            pos = if t < 0.65 {
                mix(from, base, t / 0.65)
            } else {
                mix(base, edge, (t - 0.65) / 0.7)
            };
            if t < 1.35 {
                pos.0 += (t * 24.).sin() * 3.;
            }
        } else if t < 1.35 {
            pos.1 -= 45. * (std::f32::consts::PI * t / 1.35).sin();
        }
        let playing = kind == 2 && t >= 1.35;
        if t >= 1.35 {
            let elapsed = t - 1.35;
            match kind {
                0 => pos.0 += 18. * (elapsed * 1.6).sin(),
                1 => pos.1 -= 5. * (elapsed * 2.).sin().abs(),
                3 => pos.1 -= 10. * (elapsed * 3.).sin().abs(),
                4 => pos.0 += 15. * (elapsed * 2.).sin(),
                _ => {}
            }
        }
        if playing {
            pos.0 += 26. * (t * 3.).sin();
            pos.1 -= 15. * (t * 6.).sin().abs();
        }
        s.cat_pos = (
            pos.0.clamp(65. * k, (viewport.0 - 65. * k).max(65. * k)),
            pos.1.clamp(142. * k, (viewport.1 - 26. * k).max(142. * k)),
        );
        self.current = Some(s.cat_pos);
        s.action = if playing && t > 2. && (t as u32) % 3 == 1 {
            PawBoth
        } else if playing && t > 2. && (t as u32) % 3 == 2 {
            Roll
        } else if t < 1.35 || playing {
            Walk
        } else if kind == 0 || kind == 4 {
            Walk
        } else if kind == 3 && t % 2.4 < 1.1 {
            PawBoth
        } else {
            Sit
        };
        s.gait = s.action;
        s.yaw = if (playing && (t * 3.).cos() < 0.) || (!playing && from.0 > dest.0) {
            2.85
        } else {
            0.35
        };
        s.gait_phase = t * 16.;
        s.anim_time = t;
        s.action_progress = (t * 1.6).fract();
        if kind == 2 && t >= 1.35 && !self.greeted && crate::managed() {
            self.greeted = true;
            println!("play island");
        }
        true
    }
}
#[test]
fn visit_and_adapt() {
    let mut v = Visits {
        enabled: true,
        adaptive: true,
        ..Default::default()
    };
    v.input((40., 30.), false);
    v.scene("1 100 250 700 960 300 940", (0., 0.), 1.);
    assert_eq!(v.pace(30.), 60.);
    let mut state = cat_core::CatWorld::new(Default::default()).snapshot();
    state.has_cursor = true;
    state.show_cat = true;
    let t = Instant::now();
    v.invite();
    v.scene("1 100 250 700 960 -2147483648 0", (0., 0.), 1.);
    assert!(!v.update(&mut state, (1920., 1080.), 0.35, t));
    v.scene("1 100 250 700 960 300 940", (0., 0.), 1.);
    assert!(v.update(&mut state, (1920., 1080.), 0.35, t));
    v.input((120., 80.), true);
    assert!(v.update(&mut state, (1920., 1080.), 0.35, t + Duration::from_secs(2)));
    assert!((state.cat_pos.0 - 300.).abs() < 30.);
    assert!(v.update(&mut state, (1920., 1080.), 0.35, t + Duration::from_secs(6)));
    assert!(!v.update(
        &mut state,
        (1920., 1080.),
        0.35,
        t + Duration::from_secs(21)
    ));
    assert!(v.start.is_none());
    v.limits = 2;
    assert_eq!(v.pace(60.), 15.);
    assert!(!v.update(&mut state, (1920., 1080.), 0.35, t));
}
