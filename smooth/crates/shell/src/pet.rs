//! Pet Island animation, gestures, and shared games.
use smooth_compose::Align;
use smooth_compose::painter::Painter;
use smooth_core::color::{Color, rgb};
use smooth_core::{Rect, rect};

use smooth_core::config::Studio;
/// How long a run of clicks may pause and still be one gesture.
pub const CLICK_MS: u64 = 320;
/// The farthest the left edge of the cat goes.

pub(crate) const HEAD: [&str; 9] = [
    "...........k...k..",
    "..........kpk.kpk.",
    ".kk.......kgdgdgk.",
    "kgk.......kgegegk.",
    "kgk.......kwwpwwk.",
    ".kgkkkkkkkkkkrryk.",
    "..kggdggdggggggk..",
    "..kgggdggdgggggk..",
    "..kggggggggwwwgk..",
];
pub(crate) const LEGS: [[&str; 2]; 2] = [["..kgkgk...kgkgk...", "..kwkwk...kwkwk..."], ["..kgk.kgk.kgk.kgk.", "..kwk.kwk.kwk.kwk."]];
pub(crate) const SLEEP: [&str; 7] = ["..........k...k...", ".........kgkkkgk..", "....kkkkkkgggggk..", "..kkggdggdgkkgkk..", ".kggggdggdgwwpwk..", ".kkkkkkggggggggk..", ".kggggkkkkkkkkk..."];

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Walk,
    Sit,
    Sleep,
    Love,
    Eat,
    Play,
    Dance,
}

pub struct Pet {
    width: f32,
    subframe: u32,
    mode: Mode,
    x: f32,
    dir: f32,
    ball: f32,
    // Per-seat care and reactions coexist, while group games use the shared clock.
    food: [u32; 3],
    joy: [u32; 3],
    reactions: [Option<(Mode, u32, bool)>; 3],
    /// Steps of a tenth of a second.
    t: u32,
    left: u32,
    idle: u32,
    say: String,
    say_left: u32,
    pub selected: usize,
    pub music: f32,
    pub low: bool,
    pub sky: Option<smooth_core::feeds::Sky>,
    visits: usize,
    pub xp: i32,
    trick: bool,
    nap_until: Option<std::time::Instant>,
    social: bool,
    clicks: u8,
}

impl Default for Pet {
    fn default() -> Self {
        Pet {
            xp: 0,
            trick: false,
            nap_until: None,
            social: false,
            selected: 0,
            music: 0.,
            low: false,
            sky: None,
            visits: 0,
            subframe: 0,
            width: 240.,
            mode: Mode::Walk,
            x: 40.0,
            dir: 1.0,
            ball: 0.0,
            food: [60; 3],
            joy: [60; 3],
            reactions: [None; 3],
            t: 0,
            left: 0,
            idle: 0,
            say: "Xin chào!".into(),
            say_left: 30,
            clicks: 0,
        }
    }
}

impl Pet {
    pub fn performing(&self) -> bool {
        self.mode != Mode::Sleep && (self.music > 0.05 || matches!(self.mode, Mode::Play | Mode::Dance | Mode::Love))
    }
    pub fn visitor(&mut self) {
        self.idle = 0;
        self.social = false;
        self.trick = false;
        self.visits = self.visits.wrapping_add(1).max(1);
        self.reactions = [None; 3];
        self.mode = [Mode::Play, Mode::Dance, Mode::Love][(self.visits - 1) % 3];
        self.left = 42;
        self.ball = self.width / 2.;
        self.speak("Chơi nào!".into());
    }
    pub fn level_up(&mut self, level: i32) {
        self.speak(format!("★ Lv {level}"));
        self.joy[self.selected] = 100;
    }
    pub fn result(&mut self, success: bool) {
        self.social = false;
        self.trick = false;
        self.reactions = [None; 3];
        self.mode = if success { Mode::Dance } else { Mode::Sit };
        self.left = 35;
        self.speak(if success { "✓ Build OK" } else { "! Build error" }.into());
    }
    pub fn click(&mut self) {
        self.clicks = self.clicks.saturating_add(1);
    }

    /// The clicks have stopped coming: do what that many of them ask for.
    pub fn clicked(&mut self) {
        let n = std::mem::take(&mut self.clicks);
        self.idle = 0;
        self.social = false;
        self.trick = n >= 5 && self.xp >= 60;
        let (food, joy) = (&mut self.food[self.selected], &mut self.joy[self.selected]);
        let (mode, left, say) = match n {
            0 => return,
            1 => {
                *joy += 8;
                (Mode::Love, 25, "Meo~ ♥")
            }
            2 if *food > 95 => (Mode::Sit, 20, "No rồi!"),
            2 => {
                *food += 20;
                (Mode::Eat, 35, "Măm măm")
            }
            3 => {
                *joy += 18;
                *food = food.saturating_sub(6);
                self.ball = if self.x < self.width / 2.0 { self.width - 40.0 } else { 20.0 };
                (Mode::Play, 80, "Cuộn len!")
            }
            _ if self.trick => (Mode::Dance, 45, "Double jump!"),
            _ => {
                *joy += 10;
                (Mode::Dance, 40, "Meo meo ♪")
            }
        };
        (*food, *joy) = ((*food).min(100), (*joy).min(100));
        if mode == Mode::Play || self.mode == Mode::Play {
            self.reactions = [None; 3];
        }
        self.reactions[self.selected] = Some((mode, left, self.trick));
        (self.mode, self.left) = (mode, left);
        self.speak(say.into());
    }

    pub fn status(&mut self) {
        let say = format!("#{}  {}%  ♥ {}%", self.selected + 1, self.food[self.selected], self.joy[self.selected]);
        self.speak(say);
    }

    fn speak(&mut self, say: String) {
        (self.say, self.say_left) = (say, 30);
    }

    /// Asleep there is little to move, so steps come less often.
    fn interpolate(&self, s: &Studio, reduced: bool) -> bool {
        !reduced && (s.get("drawing", 0) == 0 || s.get("adaptive", 1) != 0) && self.mode != Mode::Sleep
    }
    pub fn pause(&self, s: &Studio, reduced: bool) -> std::time::Duration {
        if self.interpolate(s, reduced) {
            return crate::cadence::FRAME;
        }
        std::time::Duration::from_millis(if self.mode == Mode::Sleep { 400 } else { 100 })
    }
    // Six interpolated frames per 100 ms simulation step. No accumulated
    // lag from slow frames, and no change to hunger or gesture timings.
    pub fn animate(&mut self, s: &Studio, reduced: bool, count: u32) {
        if !self.interpolate(s, reduced) {
            self.subframe = 0;
            self.step(s);
            return;
        }
        self.subframe += count;
        while self.subframe >= 6 {
            self.subframe -= 6;
            self.step(s);
        }
    }
    pub fn step(&mut self, s: &Studio) {
        self.width = s.width();
        let end = self.width - 40.;
        self.x = self.x.clamp(4., end);
        self.ball = self.ball.clamp(8., self.width - 14.);
        for slot in &mut self.reactions {
            *slot = slot.and_then(|(m, n, t)| if n > 1 { Some((m, n - 1, t)) } else { None });
        }
        self.t = self.t.wrapping_add(1);
        self.idle = self.idle.saturating_add(1);
        self.say_left = self.say_left.saturating_sub(1);
        if self.t.is_multiple_of(100) {
            for slot in 0..=s.get("party", 0).clamp(0, 2) as usize {
                self.food[slot] = self.food[slot].saturating_sub(1);
                self.joy[slot] = self.joy[slot].saturating_sub(1);
            }
            if self.food[self.selected] < 25 && self.say_left == 0 {
                self.speak("Đói quá…".into());
            }
        }
        if self.left > 0 {
            self.left -= 1;
            if self.left == 0 {
                if self.mode != Mode::Sit && !self.social {
                    self.idle = 0;
                }
                self.social = false;
                self.mode = Mode::Walk;
            }
        }
        match self.mode {
            Mode::Walk => {
                self.x += self.dir * 0.016 * s.get("speed", 100).clamp(30, 220) as f32;
                if !(4.0..=end).contains(&self.x) {
                    self.dir = -self.dir;
                    self.x = self.x.clamp(4.0, end);
                }
                if self.music <= 0.05 && self.idle > s.get("nap", 16).clamp(5, 120) as u32 * 10 {
                    self.mode = Mode::Sleep;
                    self.nap_until = Some(std::time::Instant::now() + std::time::Duration::from_secs((20 + self.t % 11) as u64));
                } else if s.get("party", 0) > 0 && self.idle.is_multiple_of(91) {
                    self.social = true;
                    self.mode = Mode::Play;
                    self.left = 32;
                } else if self.t.is_multiple_of(110) {
                    (self.mode, self.left) = (Mode::Sit, 20);
                }
            }
            Mode::Sleep if self.music > 0.05 || self.nap_until.is_some_and(|t| std::time::Instant::now() >= t) => {
                self.mode = Mode::Walk;
                self.idle = 0;
                self.nap_until = None;
            }
            Mode::Play => {
                self.dir = if self.ball > self.x + 18.0 { 1.0 } else { -1.0 };
                self.x = (self.x + self.dir * 3.0).clamp(4.0, end);
                if (self.ball - self.x - 18.0).abs() < 18.0 {
                    self.ball = (self.ball + self.dir * 50.0).clamp(8.0, self.width - 14.0);
                }
            }
            _ => {}
        }
    }

    pub fn draw(&self, p: &Painter, r: Rect, ink: Color, s: &Studio, frame_clip: bool) {
        let mut scene = s.get("scene", 0).clamp(0, 15) as usize;
        use smooth_core::feeds::Sky;
        if let Some(sky) = self.sky.filter(|_| s.get("pet_weather", 1) != 0) {
            scene = match sky {
                Sky::Clear => 5,
                Sky::Partly => 6,
                Sky::Cloudy => 8,
                Sky::Rain => 12,
                Sky::Snow => 13,
                Sky::Storm => 14,
                Sky::Fog => 15,
            };
        }
        let (sky, base, glow) = [
            (0x111d46, 0x526399, 0xffe6ae),
            (0x703664, 0xf9a1b8, 0xffd2bf),
            (0x153744, 0x659e8b, 0xf1de94),
            (0x6b3865, 0xff8053, 0xffce6d),
            (0x131a48, 0x28897f, 0x76ffd2),
            (0x984d45, 0xf0b663, 0xffdd92),
            (0x105599, 0x3acce0, 0xc9ffff),
            (0x201a44, 0x7a5185, 0xffb5a0),
            (0x315591, 0x9ac4d0, 0xfff1e2),
            (0x432e73, 0xab81de, 0xffddfa),
            (0xb84a8e, 0xffaa85, 0xffeba4),
            (0x183e29, 0x5d8547, 0xffef85),
            (0x273a58, 0x658b99, 0xc4f0ff),
            (0x597693, 0xc6dcea, 0xffffff),
            (0x25263e, 0x595375, 0xffefa4),
            (0x788894, 0xbac5c8, 0xe5f1ea),
        ][scene];
        let phase = self.subframe as f32 / 6.;
        let clock = self.t as f32 + phase;
        let dx = match self.mode {
            Mode::Walk => 0.016 * s.get("speed", 100).clamp(30, 220) as f32,
            Mode::Play => 3.,
            _ => 0.,
        };
        let x = (self.x + phase * self.dir * dx).clamp(4., r.w - 40.);
        let ink = if scene == 11 { ink } else { Color::WHITE };
        if scene != 11 {
            p.fill_gradient(r, if frame_clip { 0. } else { r.h / 2. }, &[(0., rgb(sky)), (1., rgb(base))], false);
            if scene == 15 {
                for band in 0..6 {
                    let dx = (clock * 0.027 + band as f32 * 1.3).sin() * 12.;
                    p.fill(rect(r.x + 16. + dx + band as f32 * (r.w - 46.) / 7., r.y + 6. + (band * 9 % 25) as f32, r.w * 0.28, 4.), 2., rgb(0xebf5fb).alpha(0.32));
                }
            } else if scene >= 12 {
                if scene == 14 {
                    let intensity = 1. - (clock % 65. / 3.).min(1.);
                    for j in 0..13 {
                        let x = if j < 6 { 15. - j as f32 * 0.55 } else { 18. - (j - 6) as f32 * 0.8 };
                        p.fill(rect(r.x + x, r.y + 6. + j as f32, 2.8, 1.7), 0.5, rgb(glow).alpha(0.45 + intensity * 0.55));
                    }
                }
                for i in 0..(r.w as usize / 7) {
                    let y = (clock * if scene == 13 { 0.65 } else { 2.4 } + i as f32 * 13.) % r.h;
                    p.fill(
                        rect(r.x + 4. + (i as f32 * 7. + y * 0.16) % (r.w - 8.), r.y + y, if scene == 15 { 8. } else { 1.6 }, if scene == 12 || scene == 14 { 5. } else { 2. }),
                        1.,
                        rgb(glow).alpha(0.6),
                    );
                }
            }
            let moon = r.right() - 34.;
            if scene < 12 {
                p.circle(moon, r.y + 14., 11., rgb(glow).alpha(0.15));
                p.circle(moon, r.y + 14., 7., rgb(glow));
            }
            for i in 0..(r.w as usize / 7 - 4) {
                let a = r.x + 16. + i as f32 * 7.;
                let h = ((i * i + 17 * i + 3) % 13) as f32;
                p.circle(a, r.y + 6. + h, if scene == 1 { 1.7 } else { 0.75 }, rgb(glow).alpha(0.7 + 0.22 * (clock * 0.13 + h).sin()));
                let ground = rgb(sky).alpha(0.78);
                match scene {
                    7 => {
                        p.fill(rect(a - 3., r.bottom() - 9. - h, 7., h + 6.), 1., ground);
                        p.fill(rect(a, r.bottom() - 7. - h, 2., 2.), 0., rgb(glow));
                    }
                    2 | 8 => {
                        for k in 0..4 {
                            let w = 2. + k as f32 * 2.;
                            p.fill(rect(a - w / 2., r.bottom() - 15. - h * 0.5 + k as f32 * 3., w, 5.), 2., if scene == 8 && k == 0 { ink } else { ground });
                        }
                    }
                    0 | 6 => p.fill(rect(a - 3., r.bottom() - 6. - h * 0.55, 8., 1.), 0.5, rgb(glow).alpha(0.55)),
                    4 => p.fill_gradient(rect(a - 4., r.y + 4. + (a * 0.055 + clock * 0.09).sin() * 3., 9., 20.), 3., &[(0., rgb(glow).alpha(0.45)), (1., rgb(glow).alpha(0.))], false),
                    _ => p.circle(a, r.bottom() - 6., 4. + h * 0.36, ground),
                }
            }
        }
        // Everything is placed on a grid 36 high, in the middle of the island.
        let top = r.y + (r.h - 36.0) / 2.0;
        let dot = |c: u32, x: f32, y: f32, w: f32, h: f32| p.fill(rect(r.x + x, top + y, w, h), 0.0, rgb(c));
        if scene == 11 {
            for i in (0..r.w as u32 - 16).step_by(2) {
                let x = 8.0 + i as f32;
                dot(0x1f7a4d, x, 32.0, 2.2, 3.0);
                if i % 10 == 0 {
                    dot(0x43d17a, x, 30.0, 2.0, 2.0);
                }
            }
        }
        let group = s.get("party", 0).clamp(0, 2) as usize + 1;
        let friends = [s.get("skin", 0), s.get("guest1", 1), s.get("guest2", 4)];
        let playing = self.mode == Mode::Play;
        let throw = (clock * 0.27).sin();
        let ball_x = 20. + (r.w - 40.) * (0.5 + 0.5 * throw);
        for (index, &skin) in friends.iter().take(group).enumerate() {
            let x = if group == 1 {
                x
            } else {
                let w = r.w / group as f32;
                let free = (w - 40.).max(0.);
                let u = if playing {
                    ((ball_x - index as f32 * w - 20.) / free.max(1.)).clamp(0., 1.)
                } else if self.mode == Mode::Sleep {
                    0.5
                } else {
                    0.5 + 0.48 * (clock * 0.055 + index as f32 * 2.36).sin()
                };
                index as f32 * w + 2. + free * u
            };
            let flip = if group == 1 {
                self.dir < 0.
            } else if playing {
                x + 18. > ball_x
            } else {
                (clock * 0.055 + index as f32 * 2.36).cos() < 0.
            };
            let clock = clock + index as f32 * 1.6;
            let top = top - if playing && group > 1 && (x + 18. - ball_x).abs() < 21. { 3.5 * (clock * 1.2).sin().abs() } else { 0. };
            let kind = skin.clamp(0, 21) as usize;
            let (mode, remaining, trick) = if group == 1 || playing || self.mode == Mode::Sleep {
                (self.mode, self.left, self.trick)
            } else if let Some(local) = self.reactions[index] {
                local
            } else if self.reactions.iter().any(Option::is_some) {
                (Mode::Walk, 0, false)
            } else {
                (self.mode, self.left, self.trick)
            };
            if self.clicks > 0 && index == self.selected {
                p.fill(rect(r.x + x + 1., top + 1., 34., 33.), 15., Color::WHITE.alpha(0.17));
                p.spark(r.x + x + 6., top + 6., 3., rgb(0xffdd79));
            }
            let shadow = (if mode == Mode::Dance { 0.10 } else { 0.17 }) * if mode == Mode::Sleep { 0.6 } else { 1. };
            p.fill(rect(r.x + x + 4., top + 29., 28., 3.4), 1.7, Color::BLACK.alpha(shadow));
            let (mut fur, mark, eye) = [
                (0x97a4be, 0x566586, 0xffc466),
                (0xffaf55, 0xbf5d29, 0x6ed7b2),
                (0xffe1be, 0x553e40, 0x64d7ff),
                (0xfff4da, 0xe78032, 0x85bc5e),
                (0x353747, 0xffffff, 0xffed74),
                (0xfff9ef, 0xd8bdac, 0x71ccee),
                (0xd59245, 0x66321f, 0xbbea85),
                (0x788dae, 0x405579, 0x70f6b3),
                (0xf8f0dc, 0x9f7768, 0x4fabff),
                (0x232539, 0x111422, 0xf3c748),
                (0xb68d6a, 0x5b4438, 0xffcd62),
                (0xc39b7a, 0x59473e, 0x64c5ed),
                (0xe3a053, 0x945335, 0x251e26),
                (0xf1ede2, 0x343845, 0x2b3033),
                (0xa7a1b3, 0xde9bad, 0x272536),
                (0xfada6a, 0xeea331, 0x292432),
                (0xa98755, 0x31916e, 0x252c32),
                (0x8595b3, 0x373e55, 0x61caff),
                (0xfaf0dc, 0xe9abb0, 0x452f36),
                (0xbe6c37, 0x473434, 0x271d16),
                (0xfff9ef, 0xdacdbc, 0x40383c),
                (0xc96530, 0x254e61, 0x192338),
            ][kind];
            if s.get("pet_xp", 0) >= 90 && s.get("moon_coat", 0) != 0 {
                fur = 0xadbaf8;
            }
            let sprite = |rows: &[&str], x: f32, y: f32, flip: bool| {
                for (j, row) in rows.iter().enumerate() {
                    for (i, c) in row.bytes().enumerate() {
                        let c = match c {
                            b'k' => 0x1b1c26,
                            b'g' => fur,
                            b'd' => mark,
                            b'w' => 0xffffff,
                            b'p' => 0xff8fb0,
                            b'r' => 0xe5484d,
                            b'y' => 0xffd447,
                            b'e' => eye,
                            _ => continue,
                        };
                        let i = if flip { 17 - i } else { i };
                        // A hair wider than a cell, so that no seams show at 125 %.
                        dot(c, x.round() + i as f32 * 2.0, y + j as f32 * 2.0, 2.2, 2.2);
                    }
                }
            };

            let top = top - if trick && mode == Mode::Dance { 6. * (clock * 0.48).sin().abs() } else { 0. };
            let top = top - if self.music > 0. && mode != Mode::Sleep { self.music * 5. } else { 0. };
            if kind >= 12 {
                let pixel = s.get("drawing", 0) != 0;
                let sleeping = mode == Mode::Sleep;
                let active = index == self.selected.min(group - 1) || self.reactions[index].is_some();
                let step = if sleeping { 0. } else { (clock * 0.96).sin() };
                let hop = if sleeping {
                    3.
                } else if mode == Mode::Dance {
                    -5. * (clock * 0.72).sin().abs()
                } else if mode == Mode::Love && active {
                    -2.8 * step.abs()
                } else {
                    -1.3 * step.abs()
                };
                let nod = if sleeping {
                    5.
                } else if active && mode == Mode::Eat {
                    4. * step.abs()
                } else {
                    0.
                };
                let shape = |u: f32, v: f32, w: f32, h: f32, color: u32| {
                    let x = r.x + x + if flip { 36. - u - w } else { u };
                    let y = top + v + hop;
                    if pixel {
                        // Stepped silhouettes share the same joints as the smooth rig.
                        let rows = (h / 1.65).round().max(1.) as i32;
                        for j in 0..rows {
                            let t = (2. * j as f32 + 1.) / rows as f32 - 1.;
                            let inset = (0.5 * w * (1. - (1. - t * t).sqrt())).round();
                            let ry = (y + j as f32 * h / rows as f32).round();
                            let end = (y + (j + 1) as f32 * h / rows as f32).round();
                            p.fill(rect(x.round() + inset, ry, (w.round() - 2. * inset).max(1.), (end - ry).max(1.)), 0., rgb(color));
                        }
                    } else {
                        p.fill(rect(x, y, w, h), w.min(h) * 0.49, rgb(color));
                    }
                };
                let white = 0xfff5df;
                let dark = 0x242535;
                let mouse = matches!(kind, 14 | 18);
                let bird = matches!(kind, 15 | 16 | 21);
                let paw = if bird {
                    0xff9527
                } else if mouse {
                    0xf397a1
                } else {
                    white
                };
                for (j, leg) in [8., 12., 21., 25.].into_iter().enumerate() {
                    let stride = if j == 0 || j == 3 { step } else { -step };
                    shape(leg + 1.8 * stride, 25. - stride.max(0.) * 1.8, if bird { 5. } else { 4. }, 5., paw);
                }
                if mouse {
                    for n in 0..13 {
                        let u = n as f32 / 12.;
                        shape(9. - 8. * u, 23. - 8. * u * u + 2. * (u * 4. + clock * 0.34).sin(), 2., 2., 0xf2a1a6);
                    }
                } else if bird {
                    shape(2., 16., 9., 7., fur);
                } else {
                    for n in 0..6 {
                        let u = n as f32 / 5.;
                        shape(7. - 6. * u, 19. - 7. * u + 3.8 * u * step, 5., 5., if n == 5 { white } else { fur });
                    }
                }
                shape(5., 15., 23., 13., fur);
                shape(10., 23., 16., 5., white);
                if bird {
                    shape(7., 17. + step, 14., 8., if kind == 16 { 0x624e50 } else { 0xffb331 });
                    shape(8., 19. + step, 10., 4., if kind == 16 { 0x547bb3 } else { 0xffcf54 });
                    shape(19., 14., 7., 7., white);
                    shape(18., 8. + nod, 14., 12., if kind == 16 { mark } else { fur });
                    shape(28., 15. + nod, 8., 3.5, 0xff9224);
                    shape(30., 15. + nod, 4., 1., 0xffda74);
                    if kind == 21 {
                        shape(17., 8. + nod, 14., 7., mark);
                        shape(18., 11. + nod, 10., 2., white);
                        shape(28., 15. + nod, 8., 3.5, 0xf04f36);
                        shape(7., 15. + step, 12., 10., 0x43325e);
                        shape(6., 11. + step, 5., 11., 0xffae44);
                        shape(10., 16. + step, 4., 7., 0x3eafa3);
                        shape(15., 16. + step, 2., 8., white);
                    }
                } else {
                    if mouse {
                        shape(23., 6. + nod, 8., 8., fur);
                    } else if kind != 13 && kind != 19 {
                        for j in 0..6 {
                            let t = j as f32;
                            shape(17. + 0.2 * t, 4. + t + nod, 2. + t, 3., mark);
                            shape(29. - t, 4. + t + nod, 2. + t, 3., fur);
                        }
                        shape(19., 7. + nod, 3., 4., 0xf6a697);
                    }
                    shape(17., 9. + nod, 16., 14., fur);
                    shape(21., 17. + nod, 13., 6., white);
                    if mouse {
                        shape(14., 6. + nod, 11., 11., fur);
                        shape(16., 8. + nod, 7., 7., mark);
                        shape(31., 17. + nod, 3., 3., 0xee879d);
                        for j in 0..2 {
                            shape(29., 20. + nod + j as f32 * 1.6, 6., 0.8, white);
                        }
                    } else {
                        shape(22., 11. + nod, 4., 8., white);
                        shape(30., 16. + nod, 4., 3., dark);
                        if kind == 13 {
                            shape(15., 10. + nod, 6., 11., mark);
                            for (u, v, d) in [(8., 16., 4.), (14., 20., 3.), (13., 15., 2.), (25., 9. + nod, 3.)] {
                                shape(u, v, d, d, mark);
                            }
                        } else if kind == 19 {
                            shape(6., 15., 12., 7., mark);
                            shape(15., 10. + nod, 8., 13., 0x7e452b);
                            shape(16., 11. + nod, 4., 9., 0x995935);
                            shape(23., 9. + nod, 3., 10., white);
                        } else if kind == 20 {
                            for i in 0..5 {
                                shape(13. + i as f32 * 1.5, 12. + i as f32 * 2., 9., 9., fur);
                            }
                            shape(18., 18., 8., 6., white);
                            shape(1., 12. + step, 8., 9., white);
                        } else if kind == 17 {
                            shape(6., 15., 14., 5., mark);
                            shape(24., 12. + nod, 7., 6., white);
                        } else {
                            shape(16., 16., 4., 9., white);
                        }
                        if !sleeping && mode != Mode::Eat {
                            shape(28., 21. + nod, 3., 2.5, 0xf3848d);
                        }
                    }
                }
                let ey = if bird { 11. } else { 13. };
                shape(26., ey + nod, 3.6, if sleeping { 1.2 } else { 4. }, dark);
                if !sleeping {
                    shape(26.5, ey + nod, 1.5, 1.5, 0xffffff);
                    if kind == 17 {
                        shape(27., ey + nod + 2., 2., 1., eye);
                    }
                }
                if mode == Mode::Love && active {
                    shape(24., ey + 4. + nod, 3., 1.8, 0xf6929b);
                }
            } else if s.get("drawing", 0) == 0 {
                let sleeping = mode == Mode::Sleep;
                let bob = if sleeping {
                    6.
                } else if mode == Mode::Dance {
                    -4. * (clock * 0.8).sin()
                } else if mode == Mode::Eat {
                    3.
                } else {
                    (clock * 0.7).sin()
                };
                let cx = |u: f32| r.x + x + if flip { 36. - u } else { u };
                let ball = |u, y, d, col| p.circle(cx(u), top + y, d, rgb(col));
                let fluffy = matches!(kind, 5 | 10);
                for j in 0..9 {
                    let a = j as f32;
                    ball(11. - a, 24. - a * 1.35 + (clock * 0.32 + a * 0.3).sin() * 1.6, if fluffy { 3. } else { 2. }, if j >= 6 { mark } else { fur });
                }
                p.fill(rect(cx(16.) - 11., top + 18. + bob * 0.4, 22., 12.), 6., rgb(fur));
                for j in 0..3 {
                    ball(11. + 4. * j as f32, 20. + bob * 0.4, if kind == 6 { 1.4 } else { 2. }, if kind == 3 && j == 0 { 0x362936 } else { mark });
                }
                for j in 0..2 {
                    let stride = if matches!(mode, Mode::Walk | Mode::Play) { (clock * 0.85).sin() * 2. } else { 0. };
                    ball(11. + j as f32 * 11. + if j == 0 { stride } else { -stride }, 29. + bob * 0.3, 2.8, if kind == 9 { fur } else { 0xfff7e4 });
                }
                for u in [20., 32.] {
                    for k in 0..4 {
                        ball(u, 7. + bob + k as f32 * 1.6, 1. + k as f32 * 0.8, mark);
                    }
                    ball(u, 11. + bob, 1.65, 0xffadad);
                }
                ball(26., 17. + bob, if fluffy { 10. } else { 9. }, fur);
                if matches!(kind, 2 | 8 | 11) {
                    ball(26., 18. + bob, 7., mark);
                }
                if kind == 3 {
                    ball(22., 13. + bob, 4., mark);
                    ball(30., 13. + bob, 4., 0x392f35);
                }
                for u in [22., 30.] {
                    if sleeping {
                        p.fill(rect(cx(u) - 1.8, top + 17. + bob, 3.6, 1.2), 0.6, rgb(0x292538));
                    } else {
                        ball(u, 17. + bob, 2.3, eye);
                        ball(u, 17. + bob, 1.55, 0x171420);
                        ball(u - 0.6, 16.3 + bob, 0.55, 0xffffff);
                    }
                }
                ball(24.5, 21. + bob, 2.2, 0xfff4e7);
                ball(27.5, 21. + bob, 2.2, 0xfff4e7);
                ball(26., 20. + bob, 1.3, 0xe87987);
            } else if mode == Mode::Sleep {
                sprite(&SLEEP, x, 18.0, flip);
            } else {
                let moving = matches!(mode, Mode::Walk | Mode::Play | Mode::Dance);
                let legs = LEGS[if moving { (self.t / 2 % 2) as usize } else { 0 }];
                let y = match mode {
                    Mode::Dance if self.t % 4 < 2 => 4.0,
                    Mode::Eat if self.t % 6 < 3 => 12.0,
                    _ => 10.0,
                };
                let flip = if mode == Mode::Dance { self.t / 4 % 2 == 1 } else { flip };
                sprite(&HEAD, x, y, flip);
                sprite(&legs, x, y + 18.0, flip);
            }
            if group > 1 && mode == Mode::Love {
                let t = (clock * 0.12).fract();
                let size = if index == self.selected { 11. } else { 8. };
                p.text(
                    "♥",
                    rect(r.x + x + 5. + t * 7., top + 6. - t * 8., 13., 13.),
                    smooth_compose::painter::TextStyle { size, weight: 700, align: Align::Center, color: rgb(0xff94b4).alpha(1. - t * t), wrap: false },
                );
            }
            let xp = s.get("pet_xp", 0);
            if xp >= 30 && s.get("scarf", 1) != 0 {
                let scarf = if xp >= 60 && s.get("star_charm", 1) != 0 { 0xffc249 } else { 0x71dbf2 };
                let neck = if flip { x + 10. } else { x + 20. };
                dot(scarf, neck, 20., 7., 2.5);
                dot(scarf, neck + if flip { 5. } else { 0. }, 22., 2.5, 4.);
            }
            if xp >= 60 {
                p.spark(r.x + x + 28., top + 7., 3., rgb(0xffda70));
            }
            if group > 1 && mode == Mode::Eat {
                dot(0x7eafe8, x + 8., 30., 14., 4.);
                dot(0xf8bd78, x + 10., 28., 10., 3.);
            }
            if (index == self.selected.min(group - 1) || self.reactions[index].is_some()) && remaining > 0 && mode != Mode::Sleep {
                let badge = match mode {
                    Mode::Love => "♥",
                    Mode::Eat => "●",
                    Mode::Dance => "♪",
                    Mode::Play => "✦",
                    _ => "",
                };
                p.text(badge, rect(r.x + x, top, 15., 14.), smooth_compose::painter::TextStyle { size: 11., weight: 700, align: Align::Center, color: rgb(0xffc9a2), wrap: false });
            }
            if self.low {
                dot(0xffbc74, x + 1., 8., 3., 7.);
            }
        }
        let flip = self.dir < 0.;
        if group > 1 && playing {
            let y = top + 30. - 4. * (clock * 0.27).cos().abs();
            p.circle(r.x + ball_x, y + 0.75, 5.9, rgb(0x922e51));
            p.circle(r.x + ball_x, y, 5.5, rgb(0xff5269));
            let angle = ball_x * 0.18;
            for offset in [-3., -1.5, 0., 1.5, 3.] {
                p.circle(r.x + ball_x + offset * angle.cos(), y + offset * angle.sin(), 0.85, rgb(0xffb893));
            }
            p.circle(r.x + ball_x - 1.6, y - 2., 1.45, rgb(0xffeee1));
        } else if group == 1 {
            match self.mode {
                Mode::Eat => {
                    let x = if flip { x - 12.0 } else { x + 34.0 };
                    dot(0x5b7ee5, x, 28.0, 14.0, 5.0);
                    dot(0xf2a65a, x + 2.0, 26.0, 10.0, 2.0);
                }
                Mode::Play => {
                    let y = if self.t % 6 < 3 { 22.0 } else { 18.0 };
                    dot(0xe5484d, self.ball, y, 8.0, 10.0);
                    dot(0xe5484d, self.ball - 2.0, y + 2.0, 12.0, 6.0);
                    dot(0xffb3b6, self.ball + 2.0, y + 2.0, 4.0, 2.0);
                    dot(0xe5484d, self.ball - self.dir * 14.0, 30.0, 14.0, 2.0);
                }
                Mode::Love => {
                    for k in 0..3u32 {
                        let age = (self.t + k * 4) % 12;
                        let (x, y) = (x + 6.0 + k as f32 * 11.0, 12.0 - age as f32);
                        dot(0xff6b92, x, y, 2.0, 2.0);
                        dot(0xff6b92, x + 4.0, y, 2.0, 2.0);
                        dot(0xff6b92, x, y + 2.0, 6.0, 2.0);
                        dot(0xff6b92, x + 2.0, y + 4.0, 2.0, 2.0);
                    }
                }
                _ => {}
            }
        }
        // What the cat says stands on the side that has more room.
        if self.say_left > 0 && (group == 1 || self.mode == Mode::Sit || self.say.starts_with('#') || self.say.contains("Build") || self.say.contains("Lv")) && s.get("talk", 1) != 0 {
            let (tx, align) = if x < r.w / 2.0 - 18.0 { (x + 42.0, Align::Left) } else { (x - 126.0, Align::Right) };
            let s = smooth_compose::painter::TextStyle { size: 11.0, weight: 600, align, color: ink, wrap: false };
            p.text(&self.say, rect(r.x + tx, top + 6.0, 120.0, 16.0), s);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smooth_motion_keeps_simulation_time() {
        let mut p = Pet::default();
        let s = Studio::default();
        assert_eq!(p.pause(&s, false), crate::cadence::FRAME);
        for _ in 0..60 {
            p.animate(&s, false, 1);
        }
        assert_eq!(p.t, 10);
        assert_eq!(p.pause(&s, true).as_millis(), 100);
        for _ in 0..10 {
            p.animate(&s, true, 1);
        }
        assert_eq!(p.t, 20);
    }
    #[test]
    fn shortest_island_stays_inside_and_sleeps() {
        let mut p = Pet::default();
        let mut s = Studio::default();
        s.values.insert("length".into(), 128);
        for _ in 0..180 {
            p.step(&s);
            assert!((4.0..=88.0).contains(&p.x));
        }
        assert!(p.mode == Mode::Sleep);
    }
    #[test]
    fn nap_ends_and_group_can_unlock_jump() {
        let mut p = Pet::default();
        let mut s = Studio::default();
        s.values.insert("party".into(), 2);
        for _ in 0..400 {
            p.step(&s);
            if p.mode == Mode::Sleep {
                break;
            }
        }
        assert!(p.mode == Mode::Sleep);
        p.nap_until = Some(std::time::Instant::now());
        p.step(&s);
        assert!(p.mode == Mode::Walk);
        p.xp = 60;
        for _ in 0..5 {
            p.click();
        }
        p.clicked();
        assert!(p.trick);
    }
    #[test]
    fn music_wakes_group_and_quiet_allows_rest() {
        let mut p = Pet::default();
        let s = Studio::default();
        p.mode = Mode::Sleep;
        p.music = 0.35;
        for _ in 0..240 {
            p.step(&s);
            assert!(p.mode != Mode::Sleep);
        }
        p.music = 0.;
        for _ in 0..240 {
            p.step(&s);
        }
        assert!(p.mode == Mode::Sleep);
    }
    #[test]
    fn rapid_cross_pet_gestures_are_independent() {
        let mut p = Pet::default();
        p.click();
        p.clicked();
        p.selected = 2;
        p.click();
        p.click();
        p.clicked();
        assert_eq!(p.food, [60, 60, 80]);
        assert_eq!(p.joy, [68, 60, 60]);
        assert!(matches!(p.reactions[0], Some((Mode::Love, _, _))));
        assert!(matches!(p.reactions[2], Some((Mode::Eat, _, _))));
        assert!(p.reactions[1].is_none());
    }
    #[test]
    fn clicks_choose_what_happens() {
        for (n, mode) in [(1, Mode::Love), (2, Mode::Eat), (3, Mode::Play), (5, Mode::Dance)] {
            let mut p = Pet::default();
            (0..n).for_each(|_| p.click());
            p.clicked();
            assert!(p.mode == mode);
        }
    }
}
