use super::*;
use CatCoat::*;

impl Surface {
    pub(super) fn pet_shapes(&mut self, b: &Skeleton, p: &Pose, c: CatCoat) {
        let rot = rotation(p.root.yaw, p.root.pitch, p.root.roll);
        let oval = |s: &mut Self, at: Vec3, r: Vec3, part: Part, t: f32| {
            s.ellipsoid(at, rot * Mat3::from_diagonal(r), part, t);
            s.shadow(at, r.x, p);
        };
        let mid = b.pelvis.lerp(b.chest, 0.5);
        let up = rot.y_axis;
        let forward = rot.z_axis;
        let body = match c {
            Hamster => mid - up * 5.,
            Goose => mid - forward * 4.,
            _ => mid,
        };
        match c {
            Hamster => oval(self, body, vec3(22., 22., 28.), Part::Body, 0.),
            Goose => {
                oval(self, body, vec3(20., 17., 29.), Part::Body, 0.);
                oval(
                    self,
                    body - forward * 24. + up * 6.,
                    vec3(10., 8., 13.),
                    Part::Tail,
                    0.,
                );
                for sign in [-1., 1.] {
                    let wing = body + rot.x_axis * sign * 13. - forward * 4. + up * 2.;
                    self.ellipsoid(
                        wing,
                        rot * Mat3::from_rotation_x(0.22) * Mat3::from_diagonal(vec3(9., 12., 21.)),
                        Part::Ruff,
                        0.,
                    );
                }
            }
            _ => {
                for n in 0..=6 {
                    let t = n as f32 / 6.;
                    let r = if c == Rabbit {
                        19. - 4. * t
                    } else {
                        15. + 2. * b.upright
                    };
                    oval(
                        self,
                        b.pelvis.lerp(b.chest, t),
                        Vec3::splat(r),
                        Part::Body,
                        t,
                    );
                }
            }
        }
        if c == Dog && self.breed == 16 {
            for side in [-1., 1.] {
                oval(
                    self,
                    b.chest + rot.x_axis * 10. + up * side * 4.,
                    vec3(10., 13., 14.),
                    Part::Ruff,
                    0.,
                );
                oval(
                    self,
                    b.chest - rot.x_axis * 10. + up * side * 4.,
                    vec3(10., 13., 14.),
                    Part::Ruff,
                    0.,
                );
            }
        }
        let neck = if c == Goose {
            body + forward * 14.
        } else {
            b.chest
        };
        for n in 0..=12 {
            let t = n as f32 / 12.;
            let at = neck.lerp(b.head, t)
                + if c == Goose {
                    (up * 5. - forward * 4.) * (t * std::f32::consts::PI).sin()
                } else {
                    Vec3::ZERO
                };
            let r = if c == Goose {
                7. + 4. * (1. - t).powi(4)
            } else {
                12.
            };
            oval(self, at, Vec3::splat(r), Part::Body, 1. + t);
        }
        for (i, l) in b.legs.iter().enumerate() {
            if c == Goose && i >= 2 {
                continue;
            }
            let shift = if c == Goose {
                (b.pelvis - b.chest) * vec3(0.57, 0., 0.57)
            } else {
                Vec3::ZERO
            };
            let shoulder = l.shoulder + shift;
            let foot = l.foot + shift;
            for n in 0..=9 {
                let t = n as f32 / 9.;
                let at = if c == Goose {
                    shoulder.lerp(foot, t)
                } else {
                    shoulder.lerp(l.knee, t).lerp(l.knee.lerp(foot, t), t)
                };
                let r = match c {
                    Goose => 2.6,
                    Hamster => 4.,
                    Rabbit if i >= 2 => 11. - 6. * t,
                    _ => 7. - 2. * t,
                };
                oval(self, at, Vec3::splat(r), Part::Leg(i), t);
            }
            let r = match c {
                Goose => vec3(6.8, 2.8, 10.),
                Hamster => vec3(4., 3.6, 5.),
                Rabbit if i >= 2 => vec3(6., 5., 10.),
                _ => vec3(5.6, 4.8, 7.),
            };
            oval(
                self,
                foot + forward * if c == Goose { 4. } else { 0. },
                r,
                Part::Leg(i),
                1.,
            );
        }
        if c == Rabbit {
            oval(
                self,
                b.pelvis - forward * 16. + up * 6.,
                Vec3::splat(9.),
                Part::Tail,
                0.,
            );
        }
        if c == Dog {
            for (i, at) in b.tail.iter().enumerate() {
                let t = i as f32 / 12.;
                oval(
                    self,
                    b.pelvis
                        .lerp(*at, 0.68 - 0.30 * forward.z.abs() * (1. - b.upright))
                        + rot.x_axis * (31. * t * (1. - b.upright) * forward.z.abs()),
                    Vec3::splat(5. + 2. * (t * 3.14).sin()),
                    Part::Tail,
                    t,
                );
            }
        }
        let h = b.head_axes;
        let breed = self.breed;
        let mut detail = |v: Vec3, r: Vec3, angle: f32, tag: f32| {
            self.ellipsoid(
                b.head + h * v,
                h * Mat3::from_rotation_z(angle) * Mat3::from_diagonal(r),
                if tag == 0. { Part::Head } else { Part::Ear },
                tag,
            );
        };
        detail(Vec3::ZERO, SKULL, 0., 0.);
        for (i, q) in [-1., 1.].into_iter().enumerate() {
            let tilt = p.ears[i].pitch.clamp(-0.6, 0.6);
            match c {
                Dog if matches!(breed, 11 | 13 | 16) => {
                    let size = if breed == 11 { 1.14 } else { 0.94 };
                    for row in 0..8 {
                        let f = row as f32 / 7.;
                        let center = vec3(
                            q * (14. + 6. * f + tilt * 2.),
                            13. + 17. * f * size,
                            -2. + tilt * 3.,
                        );
                        let radius = (9. - 7. * f) * size;
                        detail(center, vec3(radius, 4., radius * 0.6), -q * 0.2, 1.);
                        if row < 6 {
                            detail(
                                center + Vec3::Z * radius * 0.45,
                                vec3(radius * 0.56, 3., radius * 0.22),
                                -q * 0.2,
                                2.,
                            );
                        }
                    }
                }
                Dog if breed == 15 => detail(
                    vec3(q * 23., -3., 2.),
                    vec3(9.5, 21., 10.5),
                    q * (0.19 + tilt * 0.5),
                    1.,
                ),
                Dog => detail(
                    vec3(q * 24., 1., 1.),
                    vec3(9., 18., 11.),
                    q * (0.28 + tilt * 0.4),
                    1.,
                ),
                Rabbit => {
                    let a = -q * (0.23 + tilt * 0.35);
                    let v = vec3(q * (14. + 5. * tilt), 32., -3.);
                    detail(v, vec3(7.6, 22., 7.), a, 1.);
                    detail(v + Vec3::Z * 4., vec3(4.5, 16., 4.), a, 2.);
                }
                Hamster => {
                    let v = vec3(18. * q, 15., -3.);
                    detail(v, vec3(10., 10., 6.), 0., 1.);
                    detail(v + Vec3::Z * 3., vec3(6.8, 6.8, 4.), 0., 2.);
                    detail(vec3(13. * q, -7., 9.), vec3(14., 12., 11.), 0., 3.);
                }
                _ => {}
            }
        }
        match c {
            Dog => {
                detail(vec3(0., -7., 19.), vec3(12., 9., 10.), 0., 3.);
                detail(vec3(0., -4., 28.), vec3(5., 3.6, 3.), 0., 4.);
                detail(vec3(0., -13., 25.), vec3(4., 4. + p.mouth * 4., 2.), 0., 2.);
            }
            Goose => {
                detail(vec3(0., -5., 26.), vec3(12., 5., 14.), 0., 5.);
                detail(
                    vec3(0., -9. - p.mouth * 5., 25.),
                    vec3(11., 3., 13.),
                    0.,
                    6.,
                );
            }
            _ => {
                for q in [-1., 1.] {
                    detail(vec3(4. * q, -7., 20.), vec3(6., 5., 4.), 0., 3.);
                }
                detail(vec3(0., -4., 24.), vec3(3.4, 2.6, 2.), 0., 2.);
            }
        }
    }
}
impl Fur<'_> {
    pub(super) fn pet_color(&self, px: Pixel, l: Vec3, back: f32, pos: Vec3) -> Vec3 {
        let cream = vec3(255., 246., 226.);
        let white = vec3(255., 253., 248.);
        let pink = vec3(246., 146., 154.);
        let honey = vec3(233., 157., 76.);
        let orange = vec3(255., 144., 36.);
        let color = match px.part {
            Part::Ear => match px.along as i32 {
                1 if self.coat == Dog && self.breed == 11 => vec3(206., 103., 30.),
                1 if self.coat == Dog && self.breed == 12 => vec3(38., 36., 45.),
                1 if self.coat == Dog && self.breed == 13 => vec3(65., 76., 100.),
                1 if self.coat == Dog && self.breed == 16 => vec3(236., 228., 213.),
                1 if self.coat == Dog => vec3(116., 66., 45.),
                1 if self.coat == Hamster => vec3(186., 105., 53.),
                2 => pink,
                3 => cream,
                4 => vec3(54., 36., 34.),
                5 => orange,
                6 => vec3(212., 87., 27.),
                _ => white,
            },
            Part::Ruff => vec3(225., 233., 245.),
            Part::Leg(_) if self.coat == Goose => orange,
            Part::Leg(_) if self.coat == Hamster => pink,
            Part::Leg(_) if px.along > 0.72 => cream,
            Part::Tail if px.along > 0.74 => cream,
            Part::Head if self.coat == Hamster && (l.y < -4. || (l.z > 0. && l.x.abs() < 4.)) => {
                cream
            }
            Part::Head if self.coat == Dog && l.z > 0. && l.x.abs() < 4. - l.y * 0.14 => cream,
            Part::Head
                if self.coat == Rabbit
                    && l.z > 0.
                    && (l.x.abs() - 17.).powi(2) + (l.y + 5.).powi(2) < 14. =>
            {
                pink
            }
            Part::Body if back < -6. && self.coat != Goose => cream,
            _ => match self.coat {
                Dog if self.breed == 11 => {
                    if matches!(px.part, Part::Head) && l.y < -3.
                        || matches!(px.part, Part::Body) && px.along > 0.76
                    {
                        cream
                    } else {
                        vec3(227., 136., 48.)
                    }
                }
                Dog if self.breed == 12 => {
                    // Use the local coordinates of each body segment. An asymmetric
                    // field of rounded spots stays fixed even while the head turns.
                    let patch = match px.part {
                        Part::Head => {
                            let side = l.x.signum();
                            let x = l.x.abs();
                            ((x - 15.).powi(2) + (l.y - 10. - side * 3.).powi(2) < 16. && l.z > 1.)
                                || ((l.x + 6.).powi(2) + (l.y - 17.).powi(2) < 10. && l.z > 0.)
                                || ((l.z + 8.).powi(2) + (l.y - 5.).powi(2) < 21. && x > 8.)
                                || ((l.x - 7.).powi(2) + (l.y - 8.).powi(2) < 14. && l.z < 0.)
                        }
                        Part::Body => {
                            let v = self.torso_inverse * (pos - self.b.pelvis);
                            let u = v.z + if v.x < 0. { 5.3 } else { 0. };
                            let dot = |x: f32, y: f32, r: f32| {
                                (u - x).powi(2) + 1.13 * (v.y - y).powi(2) < r * r
                            };
                            if v.y > 11. {
                                ((v.x + 4.).powi(2) + (v.z - 5.).powi(2) < 16.)
                                    || ((v.x - 5.).powi(2) + (v.z - 20.).powi(2) < 12.)
                                    || ((v.x + 3.).powi(2) + (v.z - 32.).powi(2) < 20.)
                            } else {
                                dot(-5., 3., 3.6)
                                    || dot(5., -3., 3.1)
                                    || dot(9., 7., 4.2)
                                    || dot(18., 1., 2.5)
                                    || dot(26., 6., 3.4)
                                    || dot(32., -3., 3.9)
                                    || dot(41., 8., 2.5)
                            }
                        }
                        Part::Leg(i) => {
                            let q = self.torso_inverse * (pos - self.b.legs[i].knee);
                            let center = if i % 2 == 0 { 1.5 } else { -1.5 };
                            q.z > 0. && (q.x - center).powi(2) + (q.y + 1.).powi(2) < 5.5
                        }
                        Part::Tail => px.along > 0.82,
                        _ => false,
                    };
                    if patch { vec3(38., 35., 41.) } else { white }
                }
                Dog if self.breed == 15 => {
                    // Beagle saddle, blaze and white socks.
                    match px.part {
                        Part::Head if l.y < -3. || (l.x.abs() < 3. + 0.1 * l.y && l.z > 0.) => {
                            cream
                        }
                        Part::Body if back > 2. && px.along < 0.79 => vec3(53., 44., 43.),
                        Part::Tail if px.along > 0.65 => white,
                        Part::Leg(_) if px.along > 0.48 => cream,
                        _ => vec3(194., 103., 49.),
                    }
                }
                Dog if self.breed == 16 => {
                    if matches!(px.part, Part::Head | Part::Ruff) || back > 3. {
                        white
                    } else {
                        vec3(230., 224., 213.)
                    }
                }
                Dog if self.breed == 13 => {
                    let mask = matches!(px.part, Part::Head)
                        && (l.y < -2.
                            || ((l.x.abs() - 11.) / 8.).powi(2) + ((l.y - 2.) / 7.).powi(2) < 1.);
                    if mask || matches!(px.part, Part::Leg(_)) {
                        white
                    } else if pos.y > self.b.chest.y + 4. {
                        vec3(54., 65., 87.)
                    } else {
                        vec3(110., 126., 151.)
                    }
                }
                Dog => vec3(200., 119., 55.),
                Hamster => honey,
                Rabbit => vec3(254., 239., 232.),
                _ => white,
            },
        };
        let dy = if matches!(px.part, Part::Head | Part::Ear) {
            l.y
        } else {
            pos.y - self.b.chest.y
        };
        color * (0.955 + dy.clamp(-20., 16.) * 0.0027)
    }
}
