use cat_core::{CatAction::*, CatCoat, RenderState};
use std::time::{Duration, Instant};

const DELAY: Duration = Duration::from_secs(90);
type Pt = (f32, f32);
#[derive(Clone, Copy, Debug, PartialEq)]
struct Slot {
    at: Pt,
    scale: f32,
}

#[cfg(test)]
fn slot(r: [f32; 4], screen: Pt) -> Option<Slot> {
    let [left, top, right, bottom] = r;
    let (x, y) = (left.max(0.), top.max(0.));
    let (w, h) = (right.min(screen.0) - x, bottom.min(screen.1) - y);
    if w.min(h) < 18. || w.max(h) < 150. {
        return None;
    }
    let scale = ((h - 3.) / 102.).min((w - 3.) / 96.).min(0.76);
    let at = if w > h {
        (x + w * 0.22, y + h - 6. * scale)
    } else {
        (x + w * 0.5, y + h * 0.28)
    };
    Some(Slot { at, scale })
}
#[derive(Clone, Copy)]
struct Trip {
    start: Instant,
    from: Pt,
    dest: Slot,
    duration: f32,
    sleeping: bool,
}
#[derive(Default)]
pub(super) struct Nest {
    room_percent: Option<u8>,
    variant: u8,
    pub(super) delays: Option<(u64, u64)>,
    preview_until: Option<Instant>,
    last: Option<Instant>,
    coat: Option<CatCoat>,
    pub(super) room: Option<(i32, i32, i32)>,
    cursor: Option<Pt>,
    trip: Option<Trip>,
    check: Option<Instant>,
    pub(super) input: bool,
    /// The goose has reached the pond; `water` is the surface under it while swimming.
    pub(super) arrived: bool,
    pub(super) water: Option<Pt>,
    pond: Option<(Pt, f32)>,
    back: Option<(Instant, Pt, f32)>,
    shown: Option<(Pt, f32)>,
}
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn mix(a: Pt, b: Pt, u: f32) -> Pt {
    (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u)
}
// Points on the pond picture, as fractions of its width and height.
const SHORE: Pt = (0.52, 0.76);
const LAUNCH: Pt = (0.50, 0.59);
fn pond_point((x, y): Pt, w: f32, p: Pt) -> Pt {
    (x + w * p.0, y + w * 897. / 1752. * p.1)
}

/// Waiting loop: look around and peck on the grass, then swim a lap.
fn goose_rest(s: &mut RenderState, pond: Option<(Pt, f32)>, rest: f32) -> Option<Pt> {
    use std::f32::consts::{FRAC_PI_2, TAU};
    let t = rest % 28.;
    s.anim_time = rest;
    s.yaw = FRAC_PI_2;
    s.action = Idle;
    s.gait = Idle;
    s.action_progress = 0.;
    let (origin, w) = pond?;
    let shore = pond_point(origin, w, SHORE);
    let launch = pond_point(origin, w, LAUNCH);
    s.cat_pos = shore;
    let sink = w / 626. * 19.;
    if t < 10. {
        // Pecks at 3-4.6 s and 7-8.6 s, looking left and right in between.
        let peck = if (3.0..4.6).contains(&t) {
            Some(t - 3.)
        } else if (7.0..8.6).contains(&t) {
            Some(t - 7.)
        } else {
            None
        };
        if let Some(p) = peck {
            s.action = PawBoth;
            s.action_progress = p / 1.6;
            s.yaw = 0.8;
        } else {
            s.yaw = FRAC_PI_2 + 1.1 * (t * 1.5).sin();
        }
        None
    } else if t < 12. {
        walk(s, shore, launch, (t - 10.) / 2., t - 10.);
        None
    } else if t < 26. {
        // One lap, starting and ending at the near edge of the water.
        let a = FRAC_PI_2 + (t - 12.) / 14. * TAU;
        let (rx, ry) = (0.27, 0.09);
        let surface = pond_point(origin, w, (0.5 + rx * a.cos(), 0.50 + ry * a.sin()));
        let next = pond_point(
            origin,
            w,
            (0.5 + rx * (a + 0.05).cos(), 0.50 + ry * (a + 0.05).sin()),
        );
        s.yaw = ((next.1 - surface.1) / cat_core::ELEV_SIN).atan2(next.0 - surface.0);
        s.cat_pos = (surface.0, surface.1 + sink);
        Some(surface)
    } else {
        walk(s, launch, shore, (t - 26.) / 2., t - 26.);
        None
    }
}

fn walk(s: &mut RenderState, from: Pt, to: Pt, u: f32, t: f32) {
    s.cat_pos = mix(from, to, smooth(u));
    s.yaw = ((to.1 - from.1) / cat_core::ELEV_SIN).atan2(to.0 - from.0);
    s.action = Walk;
    s.gait = Walk;
    s.gait_phase = t * 15.;
    s.anim_time = t;
    s.action_progress = (t / 0.72).fract();
}
pub(super) fn step_world(world: &mut cat_core::CatWorld, dt: f32) {
    let old = world.params.idle_sleep_secs;
    if !world.coat.companion() || world.coat == CatCoat::Goose {
        world.params.idle_sleep_secs = f32::INFINITY;
    }
    world.step(dt);
    world.params.idle_sleep_secs = old;
}
impl Nest {
    pub(super) fn configure(&mut self, percent: u8, variant: u8) {
        if self.room_percent != Some(percent) || self.variant != variant {
            self.room_percent = Some(percent);
            self.variant = variant;
            self.trip = None;
            self.check = None;
            self.back = None;
            self.room = None;
            self.arrived = false;
        }
    }
    pub(super) fn cancel_preview(&mut self) {
        let (room_percent, variant) = (self.room_percent, self.variant);
        *self = Self {
            room_percent,
            variant,
            ..Default::default()
        };
    }
    pub(super) fn preview(&mut self, now: Instant) {
        self.preview_until = Some(now + Duration::from_secs(15));
        self.trip = None;
        self.check = None;
        self.back = None;
    }
    pub(super) fn update(
        &mut self,
        s: &mut RenderState,
        scale: f32,
        now: Instant,
        _origin: Pt,
        dpi: f32,
        screen: Pt,
    ) -> Option<f32> {
        let cat = !s.coat.companion() || s.coat == CatCoat::Dog;
        let w = (626f32 * scale * self.room_percent.unwrap_or(100) as f32 / 100.)
            .min(screen.0 - 32.)
            .min((screen.1 - 88.) * 626. / 418.)
            .max(1.);
        let x = screen.0 - w - 16.;
        let goose = s.coat == CatCoat::Goose;
        let y = screen.1 - 70. - w * if goose { 897. / 1752. } else { 418. / 626. };
        self.pond = goose.then_some(((x, y), w));
        let water = cat_render::layer::reef::marine(self.variant);
        let result = self.step(s, scale, now, || {
            if cat {
                (w >= 100.).then_some(Slot {
                    at: (x + w * 0.5, y + w * if water { 0.34 } else { 0.535 }),
                    scale: w / 626.,
                })
            } else {
                (goose && w >= 100.).then_some(Slot {
                    at: pond_point((x, y), w, SHORE),
                    scale: w / 626.,
                })
            }
        });
        self.room = ((cat || goose) && self.trip.is_some()).then_some((
            (x * dpi).round() as i32,
            (y * dpi).round() as i32,
            (w * dpi).round() as i32,
        ));
        result
    }
    fn step(
        &mut self,
        s: &mut RenderState,
        scale: f32,
        now: Instant,
        mut locate: impl FnMut() -> Option<Slot>,
    ) -> Option<f32> {
        self.arrived = false;
        self.water = None;
        let preview = self.preview_until.is_some_and(|end| {
            now < end
                && (!s.coat.companion() || matches!(s.coat, CatCoat::Goose | CatCoat::Dog))
                && s.show_cat
        });
        let expired = !preview && self.preview_until.take().is_some();
        let moved = self.cursor.replace(s.cursor_pos) != Some(s.cursor_pos) || expired;
        let changed = self.coat.replace(s.coat) != Some(s.coat);
        let input = std::mem::take(&mut self.input) || changed;
        let delay = if let Some((cat, goose)) = self.delays {
            Duration::from_secs(if s.coat == CatCoat::Goose { goose } else { cat })
        } else if s.coat.companion() {
            DELAY
        } else {
            Duration::from_secs(120)
        };
        if preview {
            self.last = Some(now);
            s.has_cursor = true;
        } else if input
            || moved
            || !s.show_cat
            || !s.has_cursor
            || (s.coat.companion() && !matches!(s.coat, CatCoat::Goose | CatCoat::Dog))
            || s.action == Stretch
        {
            self.last = Some(now);
            self.check = None;
            if self.trip.take().is_some() && moved {
                self.back = self.shown.map(|(p, k)| (now, p, k));
            }
            if input
                || !s.show_cat
                || !s.has_cursor
                || (s.coat.companion() && !matches!(s.coat, CatCoat::Goose | CatCoat::Dog))
                || s.action == Stretch
            {
                self.back = None;
            }
        }
        if let Some((start, from, k)) = self.back {
            let t = now.duration_since(start).as_secs_f32();
            if t < 0.48 {
                let to = s.cat_pos;
                walk(s, from, to, t / 0.48, t);
                return Some(k + (scale - k) * smooth(t / 0.48));
            }
            self.back = None;
        }
        if !preview && now.duration_since(*self.last.get_or_insert(now)) < delay {
            return None;
        }
        if self.check.is_none_or(|t| now >= t) {
            self.check = Some(now + Duration::from_secs(2));
            let Some(dest) = locate() else {
                self.trip = None;
                self.shown = None;
                return None;
            };
            if self.trip.is_none_or(|trip| trip.dest != dest) {
                let from = self
                    .shown
                    .filter(|_| self.trip.is_some())
                    .map_or(s.cat_pos, |p| p.0);
                let duration =
                    ((from.0 - dest.at.0).hypot(from.1 - dest.at.1) / 480.).clamp(0.55, 3.6);
                self.trip = Some(Trip {
                    start: now,
                    from,
                    dest,
                    duration,
                    sleeping: matches!(s.action, Sleep | LieDown),
                });
            }
        }
        let a = self.trip?;
        let t = now.duration_since(a.start).as_secs_f32();
        let wake = if a.sleeping { 0.42 } else { 0. };
        let u = ((t - wake) / a.duration).clamp(0., 1.);
        let rest = t - wake - a.duration;
        let k = scale + (a.dest.scale - scale) * smooth((u - 0.5) * 2.);
        s.lift = 0.;
        s.ground_speed = 0.;
        s.gait = Idle;
        s.show_dot = false;
        if t < wake {
            s.action = WakeUp;
            s.cat_pos = a.from;
            s.anim_time = t;
            s.action_progress = 0.36 * t / wake;
        } else if rest < 0. {
            walk(s, a.from, a.dest.at, u, t - wake);
        } else if cat_render::layer::reef::marine(self.variant) {
            // The same position is used for rendering and for the return trip.
            self.arrived = true;
            let u = rest * 0.72;
            let w = a.dest.scale * 626.;
            s.cat_pos = (a.dest.at.0 + w * 0.247 * u.sin(),
                         a.dest.at.1 + w * 0.094 * (1.8 * u).sin());
            s.action = Sleep;
            s.anim_time = rest;
        } else if !preview && rest >= 10. {
            self.arrived = true;
            s.cat_pos = a.dest.at;
            s.action = Sleep;
            s.gait = Sleep;
            s.anim_time = rest;
        } else if s.coat == CatCoat::Goose {
            self.arrived = true;
            s.cat_pos = a.dest.at;
            // The preview is only 15 s long, so it starts close to the swim.
            let skip = if preview { 7. } else { 0. };
            self.water = goose_rest(s, self.pond, rest + skip);
        } else {
            self.arrived = true;
            s.cat_pos = a.dest.at;
            s.yaw = if s.coat.companion() {
                0.
            } else {
                let heading =
                    ((a.dest.at.1 - a.from.1) / cat_core::ELEV_SIN).atan2(a.dest.at.0 - a.from.0);
                let turn = 2.15 - heading;
                heading + turn.sin().atan2(turn.cos()) * smooth(rest / 0.48)
            };
            if rest < 1.45 {
                s.action = LieDown;
                s.anim_time = rest;
                s.action_progress = rest / 1.45;
            } else {
                s.action = Sleep;
                s.anim_time = rest - 1.45;
                s.action_progress = (s.anim_time / 3.6).fract();
            }
        }
        self.shown = Some((s.cat_pos, k));
        Some(k)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ninety_seconds_then_wait_and_return() {
        let t = Instant::now();
        let mut s = cat_core::CatWorld::new(Default::default()).snapshot();
        s.coat = CatCoat::Goose;
        s.show_cat = true;
        s.has_cursor = true;
        s.action = Sleep;
        s.cat_pos = (800., 500.);
        let mut nest = Nest::default();
        let locate = || slot([0., 1032., 1920., 1080.], (1920., 1080.));
        for i in [0, 89] {
            assert!(
                nest.step(&mut s, 1., t + Duration::from_secs(i), locate)
                    .is_none()
            );
        }
        for (i, action) in [(90, WakeUp), (91, Walk), (95, Idle), (99, Idle)] {
            assert!(
                nest.step(&mut s, 1., t + Duration::from_secs(i), locate)
                    .is_some()
            );
            assert_eq!(s.action, action);
        }
        assert!(s.cat_pos.1 > 1032. && s.cat_pos.1 < 1080.);
        s.cursor_pos = (500., 400.);
        assert!(
            nest.step(&mut s, 1., t + Duration::from_secs(100), locate)
                .is_some()
        );
        assert_eq!(s.action, Walk);
        assert!(
            nest.step(&mut s, 1., t + Duration::from_secs(101), locate)
                .is_none()
        );
    }
    #[test]
    fn hidden_or_vertical_bar() {
        assert!(slot([0., 1078., 1920., 1126.], (1920., 1080.)).is_none());
        let p = slot([0., 0., 44., 1080.], (1920., 1080.)).unwrap();
        assert_eq!(p.at.0, 22.);
    }
}

#[test]
fn cat_room_timer_and_input() {
    let t = Instant::now();
    let mut s = cat_core::CatWorld::new(Default::default()).snapshot();
    s.has_cursor = true;
    s.show_cat = true;
    s.action = Sleep;
    s.coat = CatCoat::Orange;
    let mut n = Nest::default();
    let update = |n: &mut Nest, s: &mut RenderState, i| {
        n.update(
            s,
            1.,
            t + Duration::from_secs(i),
            (0., 0.),
            1.5,
            (1280., 720.),
        )
    };
    for i in [0, 119] {
        assert!(update(&mut n, &mut s, i).is_none());
    }
    n.input = true;
    for i in [120, 239] {
        assert!(update(&mut n, &mut s, i).is_none());
    }
    assert!(update(&mut n, &mut s, 240).is_some());
    assert_eq!(n.room.unwrap().2, 939);
    update(&mut n, &mut s, 247);
    assert_eq!(s.action, Sleep);
    assert!((s.cat_pos.0 - 951.0).abs() < 1.);
    s.cursor_pos.0 += 1.;
    update(&mut n, &mut s, 248);
    assert!(n.room.is_none());
    assert_eq!(s.action, Walk);
    s.coat = CatCoat::Rabbit;
    for i in [250, 600] {
        assert!(update(&mut n, &mut s, i).is_none());
        assert!(n.room.is_none());
    }
}

#[test]
fn real_world_waits_then_enters() {
    let t = Instant::now();
    let mut n = Nest::default();
    let mut world = cat_core::CatWorld::new(Default::default());
    world.set_bounds(1920., 1080.);
    world.params.cat_scale = 0.5;
    for i in 0..=3800 {
        world.push_input(cat_core::GlobalInput::PointerMove { x: 510., y: 460. });
        step_world(&mut world, 1. / 30.);
        let mut s = world.snapshot();
        n.update(
            &mut s,
            0.5,
            t + Duration::from_secs_f64(i as f64 / 30.),
            (0., 0.),
            1.,
            (1920., 1080.),
        );
        if (150..3600).contains(&i) {
            assert_eq!(s.action, Sit, "tick {i}");
            assert!(n.room.is_none());
        }
        if i >= 3600 {
            assert!(n.room.is_some());
        }
        if i == 3800 {
            assert_eq!(s.action, Sleep);
        }
    }
}
#[test]
fn preview_survives_mouse_then_closes() {
    let t = Instant::now();
    let mut n = Nest::default();
    n.preview(t);
    let mut s = cat_core::CatWorld::new(Default::default()).snapshot();
    s.show_cat = true;
    s.has_cursor = true;
    for i in 0..17 {
        s.cursor_pos = (i as f32 * 20., 75.);
        n.input = i == 0;
        n.update(
            &mut s,
            1.,
            t + Duration::from_secs(i),
            (0., 0.),
            1.,
            (1920., 1080.),
        );
        assert_eq!(n.room.is_some(), i < 15);
        if i == 10 {
            assert_eq!(s.action, Sleep);
        }
    }
}
