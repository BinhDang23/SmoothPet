use cat_core::{CatAction, RenderState};
use cat_render::layer::ball::Ball;

#[derive(Default)]
pub(super) struct Toy {
    pub ball: Option<Ball>,
    pub rebound: Option<f32>,
    velocity: (f32, f32),
    held: bool,
    pub grip: (bool, bool),
    offset: (f32, f32),
    chasing: bool,
    tapped: bool,
    facing: f32,
    lift: f32,
    upward: f32,
    touches: u8,
    travel: f32,
    age: f32,
    release: (f32, f32),
}
impl Toy {
    pub fn projected(&self) -> Option<Ball> {
        let mut ball = self.ball?;
        ball.pos.1 = (ball.pos.1 - self.lift).max(0.);
        Some(ball)
    }
    pub fn step(
        &mut self,
        s: &RenderState,
        options: [u8; 3],
        dt: f32,
        bounds: (f32, f32),
        scale: f32,
    ) -> Option<(f32, f32)> {
        let dt = dt.clamp(0.001, 0.08);
        let pos = s.cursor_pos;
        if !s.show_cat || !s.has_cursor || (5..10).contains(&options[0]) {
            *self = Self::default();
            return None;
        }
        let (down, press) = self.grip;
        {
            let b = self.ball.get_or_insert_with(|| Ball {
                pos: (s.cat_pos.0, s.cat_pos.1 + 39. * scale),
                alpha: 1.,
                tail: 2.1,
                options,
                ..Default::default()
            });
            b.options = options;
            if press {
                b.pos.1 = (b.pos.1 - self.lift).max(0.);
                self.lift = 0.;
                self.upward = 0.;
                self.touches = 0;
                self.facing = s.yaw;
                self.travel = 0.;
                self.tapped = false;
                self.offset = (b.pos.0 - pos.0, b.pos.1 - pos.1);
                self.held = true;
                self.velocity = (0., 0.);
                self.age = 0.;
                self.chasing = false;
            }
        }
        if down && self.held {
            let pos = (pos.0 + self.offset.0, pos.1 + self.offset.1);
            let mut b = if self.held {
                self.ball.unwrap_or_default()
            } else {
                self.velocity = (0., 0.);
                Ball {
                    pos,
                    options,
                    alpha: 1.,
                    tail: 2.1,
                    ..Default::default()
                }
            };
            self.age = 0.;
            self.held = true;
            let dx = pos.0 - b.pos.0;
            let dy = pos.1 - b.pos.1;
            let len = dx.hypot(dy);
            self.travel += len;
            let k = 1. - (-24. * dt).exp();
            let speed = (len / dt).min(1550.) / len.max(0.01);
            self.velocity.0 += (dx * speed - self.velocity.0) * k;
            self.velocity.1 += (dy * speed - self.velocity.1) * k;
            if len > 0.1 {
                b.tail = (-dy).atan2(-dx);
                b.angle += (dx + dy * 0.6) / b.radius(scale);
            }
            b.pos = pos;
            b.options = options;
            self.ball = Some(b);
            return None;
        }
        let b = self.ball.as_mut()?;
        if self.held {
            self.held = false;
            self.release = pos;
            let kick = match options[0] {
                0 => 33.,
                1 => 180.,
                2 => 141.,
                3 => 119.,
                10 => 24.,
                11 => 215.,
                12=>166.,13=>73.,
                _ => 95.,
            };
            self.upward = kick * scale;
            self.chasing = true;
            self.tapped = self.travel < 8. * scale;
            if self.tapped {
                // Preserve the pet's heading in the projected ground plane.
                let dx = self.facing.cos();
                let dy = self.facing.sin() * cat_core::ELEV_SIN;
                let speed = 420. * scale / dx.hypot(dy);
                self.velocity = (dx * speed, dy * speed);
            }
        }
        if self.chasing {
            self.age += dt;
        }
        if (pos.0 - self.release.0).hypot(pos.1 - self.release.1) > 7. || self.age > 2.35 {
            self.chasing = false;
        }
        let r = b.radius(scale);
        let (friction, elasticity): (f32, f32) = match options[0] {
            0 => (3.2, 0.45),
            1 => (2.1, 1.12),
            2 => (2.6, 1.02),
            3 => (3.4, 0.86),
            10 => (0.92, 0.72),
            11 => (1.65, 1.32),
            12=>(1.38,1.04),13=>(2.95,0.66),
            _ => (2.45, 1.),
        };
        // Project a separate vertical bounce onto the rolling ground position.
        if self.upward != 0. || self.lift > 0. {
            let gravity = match options[0]{3=>430.,13=>290.,_=>850.} * scale;
            let prev_height = self.lift;
            let prev_speed = self.upward;
            self.lift += (self.upward - 0.5 * gravity * dt) * dt;
            self.upward -= gravity * dt;
            if self.lift <= 0. {
                self.lift = 0.;
                // Resolve at ground contact. Using end-of-frame velocity injects
                // energy at low frame rates and can keep a ball bouncing forever.
                let impact = (prev_speed * prev_speed + 2. * gravity * prev_height).sqrt();
                self.upward = impact * (self.rebound.unwrap_or(0.68) * elasticity).min(0.84);
                if self.upward < 38. * scale {
                    self.upward = 0.;
                }
            }
            self.lift = self.lift.min((b.pos.1 - r).max(0.));
        }
        let drag = (-friction * dt).exp();
        let bounce = if self.tapped {
            0.
        } else {
            (self.rebound.unwrap_or(0.68) * elasticity).min(0.97)
        };
        let axis = |p: &mut f32, v: &mut f32, max: f32| {
            *p += *v * (1. - drag) / friction;
            *v *= drag;
            if *p < r {
                *p = r;
                *v = v.abs() * bounce;
            }
            if *p > max - r {
                *p = (max - r).max(r);
                *v = -v.abs() * bounce;
            }
        };
        axis(&mut b.pos.0, &mut self.velocity.0, bounds.0);
        axis(&mut b.pos.1, &mut self.velocity.1, bounds.1);
        if self.velocity.0.hypot(self.velocity.1) < 3. {
            self.velocity = (0., 0.);
        }
        let (dx, dy) = self.velocity;
        b.angle += (dx + dy * 0.6) * dt / r;
        if dx.hypot(dy) > 8. {
            b.tail = (-dy).atan2(-dx);
        }
        if !self.chasing || !matches!(s.action, CatAction::Idle | CatAction::Walk | CatAction::Run)
        {
            return None;
        }
        if self.tapped && dx.hypot(dy) < 3. {
            self.chasing = false;
            return None;
        }
        let reach = cat_core::PAW_REACH * cat_core::MODEL_SCALE * scale;
        let paw = (
            s.cat_pos.0 + reach * s.yaw.cos(),
            s.cat_pos.1 + reach * s.yaw.sin() * cat_core::ELEV_SIN,
        );
        if self.age > 0.17
            && dx.hypot(dy) < 210.
            && (paw.0 - b.pos.0).hypot(paw.1 - b.pos.1) < r + 12. * scale
        {
            if !self.tapped
                && self.age < 1.9
                && dx.hypot(dy) < 95.
                && self.touches < 2
                && self.lift < r
            {
                self.touches += 1;
                self.upward = 90. * scale * elasticity;
                let power=match options[0]{12=>285.,10=>152.,13=>118.,_=>200.};
                let turn=if self.touches%2==1{0.22}else{-0.22};
                self.velocity = ((s.yaw+turn).cos() * power * scale, (s.yaw+turn).sin() * power * 0.55 * scale);
                b.angle += 0.5;
            } else if dx.hypot(dy) < 35. {
                self.velocity = (0., 0.);
                self.chasing = false;
            }
        }
        Some(b.pos)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use cat_core::{CatWorld, GlobalInput};
    #[test]
    fn taps_follow_projected_heading_in_eight_directions() {
        let mut s = CatWorld::new(Default::default()).snapshot();
        s.show_cat = true;
        s.has_cursor = true;
        s.cursor_pos = (500., 400.);
        for k in 0..8 {
            s.yaw = k as f32 * std::f32::consts::FRAC_PI_4;
            let mut t = Toy::default();
            t.ball = Some(Ball {
                pos: s.cursor_pos,
                alpha: 1.,
                ..Default::default()
            });
            t.grip = (false, true);
            t.step(&s, [0, 0, 1], 0.033, (1000., 800.), 1.);
            let (x, y) = t.velocity;
            assert!(x * s.yaw.cos() + y * s.yaw.sin() > 0.);
            assert!((x * s.yaw.sin() * cat_core::ELEV_SIN - y * s.yaw.cos()).abs() < 0.001);
        }
    }
    #[test]
    fn yarn_persists_under_pet_and_can_be_thrown_again() {
        let mut w = CatWorld::new(Default::default());
        w.push_input(GlobalInput::PointerMove { x: 450., y: 310. });
        w.step(0.03);
        let mut state = w.snapshot();
        let mut toy = Toy::default();
        let tick = |t: &mut Toy, s: &RenderState| t.step(s, [0, 0, 1], 0.033, (1024., 768.), 1.);
        tick(&mut toy, &state);
        let initial = toy.ball.unwrap().pos;
        assert_eq!(initial, (state.cat_pos.0, state.cat_pos.1 + 39.));
        for action in [
            CatAction::Sleep,
            CatAction::Roll,
            CatAction::Loading,
            CatAction::Stretch,
            CatAction::Idle,
        ] {
            state.action = action;
            for _ in 0..120 {
                assert!(tick(&mut toy, &state).is_none());
            }
            assert_eq!(initial, toy.ball.unwrap().pos);
        }
        state.cursor_pos = initial;
        toy.grip = (true, true);
        tick(&mut toy, &state);
        toy.grip = (true, false);
        state.cursor_pos.0 += 50.;
        tick(&mut toy, &state);
        assert_eq!(toy.ball.unwrap().pos, state.cursor_pos);
        toy.grip = (false, false);
        assert!(tick(&mut toy, &state).is_some());
        for _ in 0..140 {
            tick(&mut toy, &state);
        }
        let end = toy.ball.unwrap();
        assert_eq!(end.alpha, 1.);
        assert!(end.pos.0 > initial.0 + 60.);
        assert_eq!(toy.velocity, (0., 0.));
        state.cursor_pos = end.pos;
        toy.grip = (false, true);
        assert!(tick(&mut toy, &state).is_some());
        assert_ne!(toy.ball.unwrap().pos, end.pos);
        toy.step(&state, [5, 0, 1], 0.03, (1024., 768.), 1.);
        assert!(toy.ball.is_none());
    }
    #[test]
    fn all_types_stay_visible_after_chase_and_change_in_place() {
        let mut w = CatWorld::new(Default::default());
        w.push_input(GlobalInput::PointerMove { x: 180., y: 120. });
        w.step(0.03);
        let mut s = w.snapshot();
        let mut t = Toy::default();
        for kind in [0, 1, 2, 3, 4, 10, 11,12,13, 0] {
            let options = [kind, kind % 5, 1];
            for action in [
                CatAction::Idle,
                CatAction::Stretch,
                CatAction::Sleep,
                CatAction::Run,
            ] {
                s.action = action;
                for _ in 0..90 {
                    t.step(&s, options, 0.033, (800., 600.), 1.);
                }
                let b = t.ball.unwrap();
                assert_eq!(b.options, options);
                assert_eq!(b.alpha, 1.);
            }
            let start = t.ball.unwrap().pos;
            s.cursor_pos = start;
            t.grip = (true, true);
            t.step(&s, options, 0.033, (800., 600.), 1.);
            s.cursor_pos.0 -= 35.;
            t.grip = (true, false);
            t.step(&s, options, 0.033, (800., 600.), 1.);
            assert_eq!(t.ball.unwrap().pos, s.cursor_pos);
            t.grip = (false, false);
            for _ in 0..150 {
                t.step(&s, options, 0.033, (800., 600.), 1.);
            }
            assert!(!t.chasing && t.ball.is_some());
            assert_eq!((t.lift, t.upward), (0., 0.));
        }
    }
    #[test]
    fn hide_cancels_grip_and_chase() {
        let mut s = CatWorld::new(Default::default()).snapshot();
        s.has_cursor = true;
        s.show_cat = true;
        let mut toy = Toy::default();
        for hidden in 5..10 {
            toy.step(&s, [0, 2, 1], 0.033, (800., 600.), 1.);
            assert!(toy.ball.is_some());
            toy.grip = (true, true);
            assert_eq!(toy.step(&s, [hidden, 2, 1], 0.033, (800., 600.), 1.), None);
            assert!(toy.ball.is_none() && !toy.grip.0);
        }
    }
    #[test]
    fn drag_throw_bounce_cancel() {
        let mut t = Toy::default();
        let mut w = CatWorld::new(Default::default());
        let mv = |x| GlobalInput::PointerMove { x, y: 120. };
        let step = |t: &mut Toy, w: &mut CatWorld| {
            w.chase = t.step(&w.snapshot(), [1, 1, 1], 0.033, (400., 300.), 1.);
            w.step(0.033);
        };
        w.push_input(mv(180.));
        step(&mut t, &mut w);
        let pos = t.ball.unwrap().pos;
        w.push_input(GlobalInput::PointerMove { x: pos.0, y: pos.1 });
        w.step(0.033);
        t.grip = (true, true);
        step(&mut t, &mut w);
        t.grip = (true, false);
        w.push_input(mv(210.));
        step(&mut t, &mut w);
        w.push_input(mv(350.));
        step(&mut t, &mut w);
        assert_eq!(t.ball.unwrap().pos.0, 350.);
        t.grip = (false, false);
        step(&mut t, &mut w);
        assert!(w.chase.unwrap().0 > 350.);
        for _ in 0..6 {
            step(&mut t, &mut w);
            assert!(t.ball.unwrap().pos.0 <= 386.);
        }
        assert!(t.velocity.0 < 0.);
        assert_eq!(w.snapshot().cursor_pos.0, 350.);
        w.push_input(mv(300.));
        step(&mut t, &mut w);
        assert!(t.ball.is_some() && w.chase.is_none());
    }
}
