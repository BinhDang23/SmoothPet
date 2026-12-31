//! Local, premultiplied BGRA drawing for the Windows overlay.
use super::Layer;
#[test]
fn reef_frames_survive_scale_and_clicks(){
    for scale in [0.35,0.8,1.,3.]{
        let mut distinct=std::collections::HashSet::new();
        for id in [14,17,18,19,20,21]{
            let mut layer=Layer::default();
            for hit in [0.,1.,-1.]{
                layer.reef((1919.,1079.),scale,1.25,(1920,1080),1.8,0.,id,hit);
                assert!(layer.x+layer.width<=1920 && layer.y+layer.height<=1080);
                let n=layer.bgra.chunks_exact(4).filter(|v|v[3]>128).count();
                assert!(n as f32>=540.*(scale*1.25).powi(2),"{id} {scale} {n}");
                assert!(layer.bgra.chunks_exact(4).all(|v|v[..3].iter().all(|x|*x<=v[3])));
                assert!(distinct.insert(layer.bgra.clone()));
            }
        }
    }
}
use std::f32::consts::{PI, TAU};
use tiny_skia::*;
struct Canvas<'a> {
    p: PixmapMut<'a>,
    tr: Transform,
}
fn color(c: u32, a: u8) -> Color {
    Color::from_rgba8(c as u8, (c >> 8) as u8, (c >> 16) as u8, a)
}
fn oval(x: f32, y: f32, w: f32, h: f32) -> Path {
    PathBuilder::from_oval(Rect::from_xywh(x - w, y - h, w * 2., h * 2.).unwrap()).unwrap()
}
fn shape(x: f32, y: f32, segs: &[[f32; 4]]) -> Path {
    let mut p = PathBuilder::new();
    p.move_to(x, y);
    for &[a, b, c, d] in segs {
        p.quad_to(a, b, c, d);
    }
    p.finish().unwrap()
}
impl Canvas<'_> {
    fn fill(&mut self, path: Path, c: u32, d: u32, a: u8) {
        let b = path.bounds();
        let mut p = Paint::default();
        p.set_color(color(c, a));
        if c != d {
            if let Some(shader) = LinearGradient::new(
                Point::from_xy(0., b.top()),
                Point::from_xy(0., b.bottom()),
                vec![
                    GradientStop::new(0., color(c, a)),
                    GradientStop::new(1., color(d, a)),
                ],
                SpreadMode::Pad,
                Transform::identity(),
            ) {
                p.shader = shader;
            }
        }
        self.p
            .fill_path(&path, &p, FillRule::Winding, self.tr, None);
    }
    fn dot(&mut self, x: f32, y: f32, r: f32, c: u32, a: u8) {
        self.fill(oval(x, y, r, r), c, c, a)
    }
    fn line(&mut self, path: Path, c: u32, width: f32, a: u8) {
        let mut p = Paint::default();
        p.set_color(color(c, a));
        self.p.stroke_path(
            &path,
            &p,
            &Stroke {
                width,
                line_cap: LineCap::Round,
                ..Default::default()
            },
            self.tr,
            None,
        );
    }
    fn eye(&mut self, x: f32, y: f32, r: f32) {
        self.dot(x, y, r + 0.8, 0xfff6df, 255);
        self.dot(x, y, r, 0x102442, 255);
        self.dot(x + r * 0.22, y - r * 0.32, r * 0.34, 0xffffff, 255);
        self.dot(x - r * 0.35, y + r * 0.4, r * 0.16, 0x73eaff, 245);
    }
    fn animal(&mut self, id: u8, t: f32, hit: f32) {
        let wave = (t * 4.).sin();
        let kick = wave * (1. + hit.abs());
        match id {
            17 => {
                for s in [-1., 1.] {
                    let tip = s * (27. + kick * 5.);
                    self.fill(
                        shape(
                            1.,
                            s * 9.,
                            &[[26., s * 9., 18., tip], [8., s * 24., 1., s * 9.]],
                        ),
                        0xaff2bc,
                        0x178785,
                        255,
                    );
                    self.fill(
                        oval(-19., s * (10. + 2. * wave), 7., 4.),
                        0x94ebb1,
                        0x208479,
                        255,
                    );
                }
                self.fill(oval(20., 0., 11., 9.), 0xc1ffb0, 0x32ad88, 255);
                self.fill(oval(-3., 0., 22., 16.), 0xfde391, 0xeda349, 255);
                self.fill(oval(-3., -1., 20., 14.), 0x69e4a0, 0x075d65, 255);
                for (x, y, r) in [
                    (-4., -2., 7.),
                    (9., -1., 5.),
                    (-16., -1., 4.),
                    (-10., 8., 4.),
                    (3., 8., 4.),
                    (-11., -10., 3.),
                    (3., -10., 3.),
                ] {
                    let mut p = PathBuilder::new();
                    for j in 0..6 {
                        let a = j as f32 * PI / 3.;
                        let u = x + r * a.cos();
                        let v = y + r * a.sin();
                        if j == 0 {
                            p.move_to(u, v)
                        } else {
                            p.line_to(u, v)
                        }
                    }
                    p.close();
                    self.fill(p.finish().unwrap(), 0x166e61, 0x164b48, 185);
                }
                self.eye(24., -2., 3.);
                self.dot(29., 1., 0.8, 0x0d5a54, 255);
            }
            18 => {
                for i in -3..=3 {
                    let x = i as f32 * 5.;
                    let q = (t * 3. + x * 0.2).sin() * 5.;
                    self.line(
                        shape(
                            x,
                            0.,
                            &[
                                [x + q, 9., x, 15.],
                                [x - q, 21., x + q, 27. + 4. * (t + x).cos()],
                            ],
                        ),
                        if i % 2 == 0 { 0x90ecff } else { 0xffabea },
                        if i % 2 == 0 { 2.5 } else { 1.4 },
                        210,
                    );
                }
                let w = 22. + kick * 2.;
                self.fill(
                    shape(
                        -w,
                        2.,
                        &[[-w, -24., 0., -24.], [w, -24., w, 2.], [0., 12., -w, 2.]],
                    ),
                    0x94ffff,
                    0x9751e5,
                    225,
                );
                for i in -2..=2 {
                    self.fill(
                        oval(i as f32 * w * 0.37, 2., w * 0.23, 4.),
                        0xf5caff,
                        0xbf72fd,
                        220,
                    );
                }
                self.line(
                    shape(-14., -11., &[[-10., -19., -3., -19.]]),
                    0xffffff,
                    2.8,
                    195,
                );
                self.eye(-7., -6., 2.7);
                self.eye(7., -6., 2.7);
            }
            19 => {
                for i in -4..4 {
                    let x = (i as f32 + 0.5) * 4.;
                    let u = x * 1.65;
                    let v = 15. + (t * 4. + x).sin() * (4. + 3. * hit.abs());
                    let arm = shape(
                        x,
                        0.,
                        &[
                            [x, 22., u, v],
                            [u + x.signum() * 6., v - 7., u + 2., v - 7.],
                        ],
                    );
                    self.line(arm.clone(), 0xb43371, 6., 255);
                    self.line(arm, 0xff8e87, 3., 255);
                    self.dot(u, v, 1.5, 0xffdfbf, 255);
                }
                self.fill(oval(0., -7. + wave, 19., 18.), 0xffab75, 0xe33171, 255);
                for i in 0..4 {
                    self.dot(-12. + 4. * i as f32, -16. + wave, 1.7, 0xffddaf, 220);
                }
                for x in [-8., 8.] {
                    self.eye(x, -5. + wave, 3.6);
                    self.fill(oval(x * 1.45, wave, 3., 1.4), 0xffc6b5, 0xff949b, 235);
                }
                self.dot(0., wave, 3., 0xffb097, 255);
                self.dot(0., wave, 1.6, 0x862951, 255);
            }
            20 => {
                self.line(
                    shape(-9., 0., &[[-32., 3., -46., kick * 5.]]),
                    0x35458f,
                    1.8,
                    255,
                );
                for s in [-1., 1.] {
                    let tip = s * (29. + kick * 5.);
                    self.fill(
                        shape(
                            -19.,
                            0.,
                            &[
                                [-8., s * 7., -10., tip],
                                [3., s * 23., 20., s * 5.],
                                [31., s * 7., 25., s * 1.],
                                [12., -s * 2., -19., 0.],
                            ],
                        ),
                        0x62dbfc,
                        0x353281,
                        255,
                    );
                    for j in 0..5 {
                        let q = j as f32;
                        self.dot(-7. + 4. * q, s * (13. - q * 1.7), 1.1, 0xc7f6ff, 220);
                    }
                    self.eye(16., s * 4., 2.3);
                }
                self.line(shape(-15., 0., &[[4., -2., 19., 0.]]), 0x8bc6ff, 2., 178);
            }
            _ => {
                let r = 18. + 7. * hit.abs() + wave * 0.9;
                self.fill(
                    shape(
                        -15.,
                        0.,
                        &[
                            [-34., -22. + kick * 3., -30., 0.],
                            [-34., 22. + kick * 3., -15., 0.],
                        ],
                    ),
                    0xffbd48,
                    0xf66428,
                    255,
                );
                for j in 0..18 {
                    let a = j as f32 * TAU / 18.;
                    let x = a.cos();
                    let y = a.sin();
                    self.line(
                        shape(
                            x * (r - 2.),
                            y * (r - 2.),
                            &[[x * r, y * r, x * (r + 3.), y * (r + 3.)]],
                        ),
                        0xfaad40,
                        2.,
                        255,
                    );
                }
                self.fill(oval(0., 0., r, r), 0xffe973, 0xf7811b, 255);
                self.fill(
                    oval(0., r * 0.46, r * 0.85, r * 0.53),
                    0xffd984,
                    0xfff6df,
                    255,
                );
                for (x, y) in [(-11., -5.), (-5., -10.), (2., -12.), (-4., -3.), (-12., 2.)] {
                    self.dot(x, y, 1.8, 0x99412e, 225);
                }
                self.fill(oval(-7., 4., 7., 3. + wave), 0xffc74b, 0xe66a25, 245);
                self.eye(9., -4., 4.);
                self.dot(r, 2., 3., 0xff976d, 255);
                self.dot(r, 2., 1.6, 0x973e32, 255);
            }
        }
    }
}
impl Layer {
    pub fn reef(
        &mut self,
        pos: (f32, f32),
        scale: f32,
        dpi: f32,
        screen: (i32, i32),
        t: f32,
        yaw: f32,
        id: u8,
        hit: f32,
    ) {
        let k = scale * dpi;
        let w = ((166. * k).ceil() as i32).clamp(1, screen.0);
        let h = ((132. * k).ceil() as i32).clamp(1, screen.1);
        self.width = w;
        self.height = h;
        self.x = ((pos.0 * dpi) as i32 - w / 2).clamp(0, screen.0 - w);
        self.y = ((pos.1 * dpi) as i32 - h / 2).clamp(0, screen.1 - h);
        self.bgra.resize((w * h * 4) as usize, 0);
        self.bgra.fill(0);
        let mut c = Canvas {
            p: PixmapMut::from_bytes(&mut self.bgra, w as u32, h as u32).unwrap(),
            tr: Transform::identity(),
        };
        let base = Transform::from_row(k, 0., 0., k, w as f32 / 2., h as f32 / 2.);
        c.tr = base;
        for i in 0..9 {
            let z = i as f32;
            let a = (t * 0.39 + z * 0.371).fract();
            let x = (z * 7.5).sin() * 42. + 5. * (3. * a + z).cos();
            let y = 44. - 98. * a;
            let r = 1. + z % 3.;
            let alpha = (155. * (PI * a).sin()) as u8;
            c.line(oval(x, y, r, r), 0x98efff, 0.85, alpha);
            c.dot(x - r * 0.3, y - r * 0.4, 0.55, 0xffffff, alpha);
        }
        let facing = if yaw.cos() < 0. { -1. } else { 1. };
        let group = id == 14;
        for j in 0..if group { 5 } else { 1 } {
            let phase = t * 1.55 + j as f32 * 2.;
            let (x, y, size, animal) = if group {
                [
                    (-35., -22., 0.58, 18),
                    (32., -23., 0.63, 20),
                    (-36., 19., 0.68, 17),
                    (33., 21., 0.61, 21),
                    (0., 0., 0.75, 19),
                ][j]
            } else {
                (0., 0., 1.36, id)
            };
            let burst = 1. + 0.24 * (-hit).max(0.);
            let px = x * burst + 5. * phase.sin() + hit.max(0.) * 11. * facing;
            let py = y * burst + 4. * (phase * 1.4).cos() - hit.abs() * 6.;
            let angle = 0.12 * phase.cos() + hit * 0.33;
            let (a, b) = angle.sin_cos();
            let f = k * size;
            c.tr = Transform::from_row(
                f * b * facing,
                f * a * facing,
                -f * a,
                f * b,
                w as f32 / 2. + px * k,
                h as f32 / 2. + py * k,
            );
            c.animal(animal, t + j as f32, hit);
        }
        c.tr = base;
        if hit.abs() > 0.01 {
            let col = if hit < 0. { 0xff9bee } else { 0x85ffef };
            let r = 48. - hit.abs() * 23.;
            c.line(oval(0., 0., r, r * 0.8), col, 1.3, (170. * hit.abs()) as u8);
            for i in 0..12 {
                let a = i as f32 * TAU / 12. + hit;
                let x = r * a.cos();
                let y = r * a.sin() * 0.8;
                c.fill(oval(x, y, 3., 0.85), col, col, (255. * hit.abs()) as u8);
                c.fill(
                    oval(x, y, 0.85, 3.),
                    0xffffff,
                    col,
                    (255. * hit.abs()) as u8,
                );
            }
        }
    }
}
