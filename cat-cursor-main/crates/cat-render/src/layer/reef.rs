//! Small articulated swimmers. Bodies are shaded once per size bucket.
//! All fins, tentacles, tails, faces and gestures run on one continuous clock.
use super::Layer;
use cat_core::{GlobalInput, MouseButton};
use std::f32::consts::{PI, TAU};
use tiny_skia::*;
type Pt = (f32, f32);
pub fn marine(id: u8) -> bool {
    matches!(id, 14 | 17..=25)
}
fn ease(v: f32) -> f32 {
    let x = v.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
fn pulse(t: f32, peak: f32, end: f32) -> f32 {
    ease(t / peak) * (1. - ease((t - peak) / (end - peak)))
}
fn local(tr: Transform, x: f32, y: f32, angle: f32, sx: f32, sy: f32) -> Transform {
    let (s, c) = angle.sin_cos();
    tr.pre_concat(Transform::from_row(c * sx, s * sx, -s * sy, c * sy, x, y))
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
fn color(c: u32, a: u8) -> Color {
    Color::from_rgba8(c as u8, (c >> 8) as u8, (c >> 16) as u8, a)
}
struct Canvas<'a> {
    p: PixmapMut<'a>,
    tr: Transform,
}
impl Canvas<'_> {
    fn fill(&mut self, path: Path, c: u32, d: u32, a: u8) {
        let b = path.bounds();
        let mut p = Paint::default();
        p.set_color(color(c, a));
        if c != d {
            if let Some(g) = LinearGradient::new(
                Point::from_xy(0., b.top()),
                Point::from_xy(0., b.bottom()),
                vec![
                    GradientStop::new(0., color(c, a)),
                    GradientStop::new(1., color(d, a)),
                ],
                SpreadMode::Pad,
                Transform::identity(),
            ) {
                p.shader = g;
            }
        }
        self.p
            .fill_path(&path, &p, FillRule::Winding, self.tr, None);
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
                line_join: LineJoin::Round,
                ..Default::default()
            },
            self.tr,
            None,
        )
    }
    fn shell(&mut self, path: Path, hi: u32, lo: u32, rim: u32, width: f32) {
        self.line(path.clone(), rim, width, 255);
        self.fill(path, hi, lo, 255);
    }
    fn dot(&mut self, x: f32, y: f32, r: f32, c: u32, a: u8) {
        self.fill(oval(x, y, r, r), c, c, a)
    }
    fn eye(&mut self, x: f32, y: f32, r: f32, look: f32, open: f32) {
        if open < 0.16 {
            self.line(
                shape(x - r, y, &[[x, y + 2., x + r, y]]),
                0x281f40,
                1.65,
                255,
            );
            return;
        }
        let h = r * open;
        self.fill(oval(x, y, r + 0.85, h + 0.85), 0x351f40, 0x723858, 255);
        self.fill(oval(x, y, r, h), 0xfff5cb, 0xfdfaff, 255);
        let u = x + r * look * 0.17;
        self.fill(oval(u, y, r * 0.85, h * 0.94), 0x10152c, 0x22568c, 255);
        self.fill(
            oval(u, y - h * 0.14, r * 0.7, h * 0.68),
            0x070c25,
            0x122043,
            255,
        );
        self.fill(
            oval(u - r * 0.27, y - h * 0.36, r * 0.32, h * 0.32),
            0xffffff,
            0xf8fdff,
            255,
        );
        self.dot(u + r * 0.4, y + h * 0.38, r * 0.14, 0xc1ffff, 250);
    }
    fn glint(&mut self, x: f32, y: f32, r: f32, hue: u32, a: u8) {
        let cross = shape(
            x - r,
            y,
            &[
                [x, y, x, y - r],
                [x, y, x + r, y],
                [x, y, x, y + r],
                [x, y, x - r, y],
            ],
        );
        self.fill(cross, 0xffffff, hue, a);
    }
    fn bubble(&mut self, x: f32, y: f32, r: f32, a: u8) {
        self.fill(oval(x, y, r, r), 0x98fff8, 0x557cfc, a / 4);
        self.line(oval(x, y, r, r), 0x9ff5ff, 0.82, a);
        self.dot(x - r * 0.28, y - r * 0.4, r * 0.26, 0xffffff, a);
    }
    // Tropical reef fish. The three silhouettes, masks and fin rays are distinct.
    fn body(&mut self, id: u8) {
        let ink = 0x19213d;
        match id {
            22 => {
                self.shell(
                    shape(
                        -13.,
                        -7.,
                        &[
                            [-11., -16., -6., -13.],
                            [1., -20., 8., -13.],
                            [12., -9., 12., -5.],
                        ],
                    ),
                    0xffb737,
                    0xdd4216,
                    ink,
                    2.6,
                );
                self.shell(
                    shape(-12., 6., &[[-18., 15., -6., 13.], [0., 15., 4., 8.]]),
                    0xff8421,
                    0xfb4810,
                    ink,
                    2.8,
                );
                self.shell(
                    shape(
                        -20.,
                        -3.,
                        &[
                            [-7., -13., 5., -12.],
                            [17., -12., 21., -3.],
                            [25., 5., 14., 10.],
                            [4., 15., -6., 10.],
                            [-17., 4., -20., 3.],
                            [-22., 0., -20., -3.],
                        ],
                    ),
                    0xffc642,
                    0xf14312,
                    ink,
                    3.1,
                );
                self.fill(
                    shape(-16., 0., &[[4., 9., 21., 2.], [13., 16., -3., 10.]]),
                    0xff6b14,
                    0xffdb82,
                    240,
                );
                for (x, y, w, h, bend) in [
                    (-16., 0., 1.5, 4., 2.),
                    (-5., 0., 3.1, 10.7, 4.),
                    (7., 0., 2.6, 11.5, -2.),
                ] {
                    self.shell(
                        shape(
                            x - w,
                            y - h,
                            &[
                                [x - w + bend, y, x - w, y + h],
                                [x, y + h + 0.5, x + w, y + h],
                                [x + w + bend, y, x + w, y - h],
                                [x, y - h - 0.5, x - w, y - h],
                            ],
                        ),
                        0xfffef3,
                        0xc4eefa,
                        ink,
                        2.2,
                    );
                }
                self.line(
                    shape(-9., -7., &[[-2., -12., 7., -10.]]),
                    0xfffae0,
                    1.4,
                    190,
                );
            }
            23 => {
                self.shell(
                    shape(
                        -19.,
                        -3.,
                        &[
                            [-17., -16., -5., -16.],
                            [10., -18., 18., -7.],
                            [29., 3., 16., 9.],
                            [-1., 19., -14., 10.],
                            [-16., 5., -19., 3.],
                        ],
                    ),
                    0x16d9ff,
                    0x3037dd,
                    0x132353,
                    3.,
                );
                self.fill(
                    shape(
                        -18.,
                        -4.,
                        &[
                            [-8., -20., 9., -12.],
                            [1., -11., -1., -7.],
                            [11., -7., 17., -3.],
                            [-6., -4., -10., 7.],
                            [-12., 11., -16., 7.],
                            [-18., 3., -18., -4.],
                        ],
                    ),
                    0x13205b,
                    0x14143c,
                    255,
                );
                self.fill(oval(-8., -4., 6., 3.6), 0x09def7, 0x2477fa, 255);
                self.fill(
                    shape(-15., 7., &[[7., 13., 22., 1.], [12., 13., -4., 13.]]),
                    0x60ebfa,
                    0xa4c7ff,
                    220,
                );
                self.line(
                    shape(-9., -13., &[[3., -18., 14., -9.]]),
                    0x93faff,
                    1.3,
                    235,
                );
                self.fill(
                    shape(-21., -4., &[[-17., -1., -10., 1.], [-16., 4., -21., 4.]]),
                    0xfff89c,
                    0xffae0a,
                    255,
                );
            }
            24 => {
                self.shell(
                    shape(
                        -15.,
                        -5.,
                        &[
                            [-6., -20., -19., -25.],
                            [2., -22., 7., -13.],
                            [17., -8., 20., -2.],
                            [22., 0., 25., 2.],
                            [18., 5., 10., 10.],
                            [-4., 23., -14., 8.],
                            [-19., 3., -15., -5.],
                        ],
                    ),
                    0xfffaad,
                    0xff9113,
                    0x592544,
                    2.4,
                );
                self.fill(
                    shape(
                        -13.,
                        -21.,
                        &[
                            [-2., -16., -6., -10.],
                            [-13., 7., -4., 14.],
                            [4., 15., 6., 12.],
                            [-2., 3., 6., -12.],
                            [4., -18., -13., -21.],
                        ],
                    ),
                    0x382c4b,
                    0x191737,
                    255,
                );
                self.fill(
                    shape(
                        5.,
                        -13.,
                        &[[-1., 4., 6., 12.], [10., 10., 13., 8.], [7., -2., 12., -9.]],
                    ),
                    0xfff8ea,
                    0xfffbdc,
                    255,
                );
                self.fill(
                    shape(
                        12.,
                        -9.,
                        &[[7., -3., 13., 8.], [16., 6., 18., 5.], [14., -1., 17., -5.]],
                    ),
                    0x352540,
                    0x111832,
                    255,
                );
                self.line(shape(-7., 12., &[[-8., 20., -16., 21.]]), 0xffda66, 2., 245);
                self.line(
                    shape(-1., -17., &[[-8., -22., -16., -23.]]),
                    0xffffed,
                    1.4,
                    205,
                );
            }
            _ => unreachable!(),
        }
        for (x, y, r) in [
            (2., -7., 1.),
            (5., -6., 0.55),
            (-10., 0., 0.7),
            (-13., -1., 0.55),
        ] {
            self.dot(x, y, r, 0xfffbe3, 165);
        }
        for row in 0..4 {
            let y = row as f32 * 2.3 - 4.8;
            for j in 0..6 {
                let x = -11. + 3.6 * j as f32 + (row % 2) as f32 * 1.8;
                self.line(
                    shape(x, y, &[[x + 1.8, y + 1.1, x, y + 2.2]]),
                    0xfffbe6,
                    0.55,
                    63,
                );
            }
        }
        self.fill(
            shape(-13., 1., &[[-3., 8., 13., 7.], [2., 14., -13., 1.]]),
            0xfff9de,
            0xfff1e2,
            60,
        );
        self.fill(oval(15., 4., 3.1, 1.35), 0xff7079, 0xff9c6a, 155);
    }
    fn fin(&mut self, id: u8, tail: bool) {
        let (a, b, d) = match id {
            22 => (0xffc441, 0xfe4314, 0x20213d),
            23 => (0xfffb82, 0xffad00, 0x152051),
            _ => (0xfffcab, 0xff8a00, 0x6d283c),
        };
        let path = if tail {
            if id == 23 {
                shape(
                    0.,
                    -2.,
                    &[
                        [-7., -9., -16., -12.],
                        [-9., -1., -15., 11.],
                        [-6., 8., 0., 2.],
                        [2., 0., 0., -2.],
                    ],
                )
            } else {
                shape(
                    0.,
                    -2.,
                    &[
                        [-12., -14., -14., -7.],
                        [-17., 0., -14., 7.],
                        [-12., 13., 0., 2.],
                        [2., 0., 0., -2.],
                    ],
                )
            }
        } else {
            shape(
                0.,
                0.,
                &[[-8., -2., -11., 3.], [-12., 10., -6., 9.], [0., 7., 0., 0.]],
            )
        };
        self.shell(path, a, b, d, 2.6);
        for i in -1..=1 {
            let s = i as f32;
            let (x, y) = if tail {
                (-12., s * 5.)
            } else {
                (-8. + s * 2., 4. + s * 2.)
            };
            self.line(
                shape(-1., 1., &[[x * 0.55, y * 0.45, x, y]]),
                0xfff4ad,
                0.8,
                185,
            );
        }
    }
}

#[test]
fn swimming_through_reversals_and_overlapping_buttons() {
    for id in [14, 17, 18, 19, 20, 21, 22, 23, 24, 25] {
        let mut reef = Reef::default();
        let mut layer = Layer::default();
        let mut min_area = usize::MAX;
        let mut clipped = 0;
        for frame in 0..192 {
            let t = frame as f32 / 60.;
            if frame == 3 || frame == 12 {
                reef.input(GlobalInput::MouseDown(MouseButton::Right), t);
            }
            if frame == 5 || frame == 14 {
                reef.input(GlobalInput::MouseUp(MouseButton::Right), t);
            }
            if frame == 25 {
                reef.input(GlobalInput::MouseDown(MouseButton::Left), t);
            }
            if frame == 110 {
                reef.input(GlobalInput::MouseUp(MouseButton::Left), t);
            }
            let pos = (540. + 130. * (t * 5.).sin(), 380. + 66. * (t * 4.).cos());
            reef.draw(&mut layer, pos, 1., 1., (1920, 1080), t, 0., id);
            let mut area = 0;
            for (i, p) in layer.bgra.chunks_exact(4).enumerate() {
                if p[3] > 128 {
                    area += 1;
                    let x = i % layer.width as usize;
                    let y = i / layer.width as usize;
                    if x == 0
                        || x == layer.width as usize - 1
                        || y == 0
                        || y == layer.height as usize - 1
                    {
                        clipped += 1;
                    }
                }
            }
            min_area = min_area.min(area);
        }
        assert!(reef.feed.at.is_none() && reef.spell.at.is_none());
        eprintln!("id {id}, min visible {min_area}, edge {clipped}");
        assert!(min_area >= 540 && clipped == 0, "{id} {min_area} {clipped}");
    }
}

// A bounded atlas: each fish has an independently hinged tail and pectoral fin.
// Tinting and silhouette work is paid once, including when reversing course.
#[derive(Default)]
struct Atlas {
    bucket: i32,
    parts: Vec<Option<Pixmap>>,
}
// Sample the premultiplied artwork only inside the part's bounds. Four
// 16-bit lanes let us interpolate BGRA together with integer weights.
fn spread(p: &[u8]) -> u64 {
    (p[0] as u64) | ((p[1] as u64) << 16) | ((p[2] as u64) << 32) | ((p[3] as u64) << 48)
}
fn blit(dst: &mut PixmapMut<'_>, src: &Pixmap, tr: Transform) {
    let Some(inv) = tr.invert() else { return };
    let (w, h) = (src.width() as usize, src.height() as usize);
    let (dw, dh) = (dst.width() as usize, dst.height() as usize);
    let mut corners = [
        Point::from_xy(0., 0.),
        Point::from_xy(w as f32, 0.),
        Point::from_xy(0., h as f32),
        Point::from_xy(w as f32, h as f32),
    ];
    tr.map_points(&mut corners);
    let (mut l, mut r, mut top, mut end) = (dw, 0, dh, 0);
    for p in corners {
        l = l.min(p.x as usize);
        r = r.max(p.x.ceil() as usize);
        top = top.min(p.y as usize);
        end = end.max(p.y.ceil() as usize);
    }
    r = r.min(dw);
    end = end.min(dh);
    if l >= r || top >= end {
        return;
    }
    let source = src.data();
    let dest = dst.data_mut();
    const MASK: u64 = 0x00ff00ff00ff00ff;
    const ROUND: u64 = 0x0080008000800080;
    let mix = |a: u64, b: u64, t: u64| ((a * (256 - t) + b * t + ROUND) >> 8) & MASK;
    let step = ((inv.sx * 65536.) as i64, (inv.ky * 65536.) as i64);
    for row in top..end {
        let mut origin = Point::from_xy(l as f32 + 0.5, row as f32 + 0.5);
        inv.map_point(&mut origin);
        let (mut x, mut y) = (
            ((origin.x - 0.5) * 65536.) as i64,
            ((origin.y - 0.5) * 65536.) as i64,
        );
        for d in dest[(row * dw + l) * 4..(row * dw + r) * 4].chunks_exact_mut(4) {
            let (i, j) = ((x >> 16) as usize, (y >> 16) as usize);
            let (fx, fy) = (((x >> 8) & 255) as u64, ((y >> 8) & 255) as u64);
            x += step.0;
            y += step.1;
            if i >= w - 1 || j >= h - 1 {
                continue;
            }
            let a = 4 * (j * w + i);
            let b = a + w * 4;
            if source[a + 3] | source[a + 7] | source[b + 3] | source[b + 7] == 0 {
                continue;
            }
            let pixel = mix(
                mix(spread(&source[a..]), spread(&source[a + 4..]), fx),
                mix(spread(&source[b..]), spread(&source[b + 4..]), fx),
                fy,
            );
            let alpha = pixel >> 48;
            let out = if alpha == 255 {
                pixel
            } else {
                pixel + (((spread(d) * (255 - alpha) + ROUND) >> 8) & MASK)
            };
            d[0] = out as u8;
            d[1] = (out >> 16) as u8;
            d[2] = (out >> 32) as u8;
            d[3] = (out >> 48) as u8;
        }
    }
}

impl Atlas {
    fn resize(&mut self, scale: f32) {
        let bucket = (scale * 1.25).ceil().clamp(2., 6.) as i32;
        if self.bucket != bucket {
            self.parts.clear();
            self.parts.resize_with(15, || None);
            self.bucket = bucket;
        }
    }
    fn draw(&mut self, c: &mut Canvas, id: u8, part: usize) {
        let (left, top, w, h) = match part {
            1 => (-19, -15, 23, 30),
            2 => (-16, -5, 21, 19),
            _ => (-25, -29, 54, 54),
        };
        self.stamp(
            c,
            (id - 22) as usize * 3 + part,
            (left, top, w, h),
            |painter| {
                if part == 0 {
                    painter.body(id)
                } else {
                    painter.fin(id, part == 1)
                }
            },
        );
    }

    fn stamp(
        &mut self,
        c: &mut Canvas,
        index: usize,
        (left, top, w, h): (i32, i32, i32, i32),
        paint: impl FnOnce(&mut Canvas),
    ) {
        let bucket = self.bucket;
        let n = bucket as f32;
        let pm = self.parts[index].get_or_insert_with(|| {
            let mut img = Pixmap::new((w * bucket) as u32, (h * bucket) as u32).unwrap();
            let mut painter = Canvas {
                p: img.as_mut(),
                tr: Transform::from_row(
                    n,
                    0.,
                    0.,
                    n,
                    -(left * bucket) as f32,
                    -(top * bucket) as f32,
                ),
            };
            paint(&mut painter);
            img
        });
        blit(
            &mut c.p,
            pm,
            local(c.tr, left as f32, top as f32, 0., 1. / n, 1. / n),
        );
    }
}
#[derive(Clone, Copy)]
struct Pose {
    t: f32,
    beat: f32,
    feed: f32,
    spell: f32,
    speed: f32,
    blink: f32,
    turn: f32,
}
impl Canvas<'_> {
    // As the fish banks toward the viewer its far eye and second fin
    // become visible. The side sprite narrows behind the frontal mask.
    fn head_on(&mut self, id: u8, turn: f32, pose: Pose) {
        let (hi, lo, ink) = match id {
            22 => (0xffb940, 0xfb4b17, 0x2b1a32),
            23 => (0x26e5ff, 0x3437cb, 0x0e204d),
            24 => (0xfff5a0, 0xff9a1c, 0x482038),
            _ => (0xffec78, 0xff871c, 0x6e2635),
        };
        let v = ease(1. - turn.abs() / 0.64);
        let w = if id == 21 {
            16. + 10. * pose.spell
        } else {
            10.8
        };
        let h = match id {
            21 => w,
            22 => 11.,
            _ => 13.5,
        };
        let x = turn * (w + if id == 21 { 1. } else { 4. });
        let a = (255. * v) as u8;
        for s in [-1., 1.] {
            let y = pose.beat.sin() * 3.;
            self.fill(
                shape(
                    s * 5.,
                    2.,
                    &[
                        [s * 20., y - 6., s * 18., y + 3.],
                        [s * 14., y + 10., s * 4., 6.],
                    ],
                ),
                hi,
                lo,
                a,
            );
        }
        self.fill(oval(x, 0., w + 1., h + 1.), ink, ink, a);
        self.fill(oval(x, 0., w, h), hi, lo, a);
        self.fill(
            oval(x, h * 0.61, w * 0.75, h * 0.34),
            0xffdda7,
            0xfff5db,
            (170. * v) as u8,
        );
        if id == 21 {
            for (dx, dy, r) in [(-0.4, -0.5, 1.4), (0., -0.65, 1.7), (0.4, -0.5, 1.4)] {
                self.dot(x + dx * w, dy * h, r, 0x973d32, a);
            }
        }
        for sign in [-1., 1.] {
            let r = if sign * turn >= 0. { 3.7 } else { 3.7 * v };
            if r > 0.36 {
                self.eye(x + sign * w * 0.54, -2., r, turn, pose.blink);
            }
        }
        self.fill(
            oval(x + turn * 3., 2.2, 1.7, 0.9 + pose.feed * 1.3),
            0x3b1b33,
            0xa0364c,
            255,
        );
    }
    fn fish(&mut self, id: u8, m: Pose, atlas: &mut Atlas, turn: f32) {
        let root = self.tr;
        let fin = m.beat.sin();
        self.tr = local(
            root,
            if id == 22 {
                -19.
            } else if id == 23 {
                -18.
            } else {
                -14.
            },
            0.,
            fin * (0.28 + m.speed * 0.23),
            0.84 + 0.16 * fin,
            1. - 0.08 * fin,
        );
        atlas.draw(self, id, 1);
        self.tr = root;
        atlas.draw(self, id, 0);
        self.tr = local(
            root,
            2.,
            1.,
            0.26 * (m.beat + 1.4).cos() - 0.45 * m.feed,
            1.,
            0.68 + 0.24 * fin,
        );
        atlas.draw(self, id, 2);
        self.tr = root;
        if turn.abs() < 0.64 {
            return;
        }
        self.eye(14., -2., 3.7, m.feed, m.blink);
        let x = if id == 24 { 22. } else { 20. };
        if m.feed > 0.4 {
            self.fill(oval(x, 2., 1.7, 2.3 * m.feed), 0x5c2042, 0xb4414a, 255);
        } else {
            self.line(
                shape(x - 3., 2., &[[x - 1., 4., x + 1., 1.]]),
                0x3b1d37,
                1.2,
                255,
            );
        }
    }
    fn turtle(&mut self, m: Pose, atlas: &mut Atlas) {
        let root = self.tr;
        let pull = m.spell;
        let wave = m.beat.sin();
        let nod = 2. * wave;
        for s in [-1., 1.] {
            self.tr = local(
                root,
                -15.,
                s * 7.,
                s * (0.56 + 0.21 * wave),
                1. - 0.72 * pull,
                s * (1. - 0.72 * pull),
            );
            self.shell(
                shape(0., 0., &[[-7., 3., -15., -3.], [-10., -11., 1., -4.]]),
                0x77d9b5,
                0x0d7480,
                0x113052,
                2.,
            );
            self.tr = local(
                root,
                7.,
                s * 8.,
                s * (-0.15 + wave * 0.68),
                1. - 0.82 * pull,
                s * (1. - 0.82 * pull),
            );
            self.shell(
                shape(
                    0.,
                    -3.,
                    &[
                        [19., -1., 15., 21.],
                        [13., 25., 11., 18.],
                        [6., 7., -5., 4.],
                    ],
                ),
                0x92f5ae,
                0x13899b,
                0x093851,
                2.1,
            );
            for i in 0..3 {
                self.dot(9. + i as f32 * 1.5, 4. + i as f32 * 4., 1.4, 0x0d6575, 180);
            }
        }
        self.tr = local(root, 21. - 15. * pull + 4. * m.feed, nod * 0.48, 0., 1., 1.);
        self.shell(oval(0., 0., 10., 9.), 0xc8ff93, 0x21b99f, 0x163954, 2.);
        self.eye(3., -1.5, 3.2, 0.6, m.blink);
        self.line(
            shape(5., 3., &[[7., 5. + m.feed, 9., 2.]]),
            0x0d4e58,
            1.25,
            255,
        );
        self.dot(8., 0., 0.75, 0x035556, 255);
        for (x, y) in [(-2., -5.), (-5., -2.), (-4., -6.)] {
            self.dot(x, y, 1., 0x2da78a, 200);
        }
        self.tr = root;
        atlas.stamp(self, 9, (-28, -19, 50, 38), |c| {
            c.shell(oval(-3., 0., 22., 16.), 0xfff9aa, 0xe19a40, 0x123649, 2.6);
            c.fill(oval(-3., -1., 20., 14.), 0xa4ffba, 0x28ba9d, 255);
            for (x, y, r) in [
                (-4., -1., 7.5),
                (9., -1., 5.5),
                (-17., -1., 4.4),
                (-11., 7.7, 4.8),
                (3., 7.7, 4.8),
                (-11., -9.5, 4.1),
                (3., -9.5, 4.1),
            ] {
                let mut p = PathBuilder::new();
                for j in 0..6 {
                    let a = j as f32 * PI / 3.;
                    let u = x + r * a.cos();
                    let v = y + r * a.sin() * 0.93;
                    if j == 0 {
                        p.move_to(u, v)
                    } else {
                        p.line_to(u, v)
                    }
                }
                p.close();
                c.fill(p.finish().unwrap(), 0x24ad84, 0x0b465e, 255);
                c.line(
                    shape(
                        x - r * 0.54,
                        y,
                        &[[x, y - r * 0.79, x + r * 0.5, y - r * 0.3]],
                    ),
                    0x79e796,
                    1.,
                    135,
                );
            }
            c.line(
                shape(-18., -7., &[[-10., -16., 1., -13.]]),
                0xffffff,
                1.7,
                177,
            );
        });
    }
    fn jelly(&mut self, m: Pose, atlas: &mut Atlas) {
        let wave = m.beat.sin();
        let w = 22. + wave * 2.8 - 4. * m.feed;
        let h = 24. - wave * 2. + 4. * m.feed;
        for fine in [true, false] {
            let mut strands = PathBuilder::new();
            let mut tips = PathBuilder::new();
            for i in -4i32..=4 {
                if (i % 2 != 0) != fine {
                    continue;
                }
                let x = i as f32 * w * 0.19;
                let a = m.beat * 0.82 + i as f32 * 0.93;
                let u = x + 5. * a.sin();
                let v = x + (7. + m.spell * 6.) * (a - 1.7).sin();
                let y = 25. + 5. * (m.t + i as f32 * 1.8).cos() - i.abs() as f32;
                strands.move_to(x, 0.);
                strands.quad_to(x - 6. * a.cos(), 8., u, 14.);
                strands.quad_to(x + 6. * (a - 1.).cos(), 21., v, y);
                tips.push_oval(Rect::from_xywh(v - 1.5, y - 1.5, 3., 3.).unwrap());
            }
            let path = strands.finish().unwrap();
            self.line(path.clone(), 0x633ec4, if fine { 2.2 } else { 4. }, 140);
            self.line(
                path,
                if fine { 0x87f4ff } else { 0xffafed },
                if fine { 1.2 } else { 2.4 },
                235,
            );
            self.fill(tips.finish().unwrap(), 0xe6ffff, 0xe6ffff, 233);
        }
        let root = self.tr;
        self.tr = local(root, 0., 0., 0., w / 22., h / 24.);
        atlas.stamp(self, 10, (-25, -27, 50, 37), |c| {
            let (w, h) = (22., 24.);
            c.shell(
                shape(
                    -w,
                    1.,
                    &[[-w, -h, 0., -h], [w, -h, w, 1.], [0., 12., -w, 1.]],
                ),
                0xa3fbff,
                0x8740d9,
                0x473485,
                1.9,
            );
            for i in -2..=2 {
                let u = i as f32;
                c.line(
                    shape(0., -h + 1., &[[u * w * 0.45, -h * 0.7, u * w * 0.39, 1.]]),
                    0xffebff,
                    1.1,
                    99,
                );
                c.fill(
                    oval(u * w * 0.38, 2. + 1.5 * (u * 1.4).cos(), w * 0.23, 4.),
                    0xf9d3ff,
                    0xa84aff,
                    230,
                );
            }
            c.line(
                shape(-w * 0.76, -10., &[[-w * 0.5, -h + 3., -3., -h + 3.]]),
                0xffffff,
                2.6,
                185,
            );

            for j in 0..7 {
                let q = j as f32 - 3.;
                c.dot(
                    q * 4.4,
                    -18. + 0.69 * q * q,
                    if j % 2 == 0 { 1.2 } else { 0.65 },
                    0xffe6ff,
                    168,
                );
            }
        });
        self.tr = root;
        for s in [-1., 1.] {
            self.dot(13. * s, -11., 1.4, 0xffffff, 180);
            self.eye(s * 7., -5., 2.9, s * 0.4, m.blink);
            self.fill(oval(s * 12., -1., 2.7, 1.3), 0xff86cb, 0xff88ce, 224);
        }
        self.line(
            shape(-2., -3., &[[0., 0. + m.feed * 3., 2., -3.]]),
            0x422364,
            1.3,
            255,
        );
    }
    fn octopus(&mut self, m: Pose, atlas: &mut Atlas) {
        let wave = m.beat.sin();
        let root = self.tr;
        for i in -4..4 {
            let x = (i as f32 + 0.5) * 4.;
            let q = m.beat + x * 0.28;
            let reach = if i == 3 || i == -4 { m.feed } else { 0. };
            let u = x * 0.67 + q.cos() * 2.;
            let v = 16. + q.sin() * 4. - 17. * reach;
            self.tr = local(
                root,
                x,
                0.,
                -u.atan2(v),
                x.signum() * (0.94 + 0.16 * q.cos()),
                u.hypot(v) / 18.,
            );
            atlas.stamp(self, 11, (-9, -5, 19, 29), |c| {
                let arm = shape(0., 0., &[[-6., 20., 0., 18.], [7., 16., 4., 11.]]);
                c.line(arm.clone(), 0x64214e, 7.2, 255);
                c.line(arm.clone(), 0xef4571, 5.5, 255);
                c.line(arm, 0xff9878, 2.2, 255);
                for (x, y, r) in [(-2., 14., 1.), (0., 17.4, 1.45), (3.6, 15., 1.1)] {
                    c.dot(x, y, r, 0xffedc6, 255);
                }
            });
        }
        self.tr = local(root, 0., 0., 0., 1., 1. - wave * 0.04);
        atlas.stamp(self, 12, (-23, -28, 46, 41), |c| {
            c.shell(
                shape(
                    -18.,
                    -5.,
                    &[
                        [-20., -24., 0., -25.],
                        [20., -24., 18., -6.],
                        [24., 10., 0., 10.],
                        [-22., 10., -18., -5.],
                    ],
                ),
                0xffb675,
                0xe3206f,
                0x751549,
                2.3,
            );
            c.line(
                shape(-12., -15., &[[-8., -21., -2., -21.]]),
                0xffedde,
                2.5,
                196,
            );

            for (x, y, r) in [
                (8., -18., 2.1),
                (13., -15., 1.),
                (11., -12., 1.4),
                (-3., -17., 0.85),
            ] {
                c.dot(x, y, r, 0xffefd9, 148);
            }
        });
        self.tr = root;
        for s in [-1., 1.] {
            self.dot(13. * s, -11., 1.5, 0xffdec3, 180);
            self.eye(s * 8., -4., 4., m.feed, m.blink);
            self.fill(oval(s * 12., 1., 3., 1.4), 0xffcfaf, 0xff8d8e, 245);
        }
        self.dot(0., 1., 3.4, 0xffac94, 255);
        self.dot(0., 1., 1.5 + 1.2 * m.spell, 0x862951, 255);
    }
    fn manta(&mut self, m: Pose) {
        let wave = m.beat.sin();
        let tip = 10. * (m.beat - 1.6).sin();
        let tail = shape(
            -8.,
            0.,
            &[[-23., 7. * wave, -30., 3. * wave], [-36., tip, -42., tip]],
        );
        self.line(tail.clone(), 0x1a2c66, 2.8, 255);
        self.line(tail, 0x80daff, 1., 222);
        for s in [-1., 1.] {
            let h = s * (28. + 6. * wave);
            let x = -11. + (m.beat - 0.9).cos() * 6.;
            self.shell(
                shape(
                    -19.,
                    0.,
                    &[
                        [-9., s * 9., x, h],
                        [x + 1., h + s * 3., x + 6., h - s * 2.],
                        [11., s * 10., 18., s * 7.],
                        [31., s * 10., 25., s * 2.],
                        [20., s * 5., 18., 0.],
                        [3., -s * 3., -19., 0.],
                    ],
                ),
                if s < 0. { 0x36ddff } else { 0x1e378a },
                if s < 0. { 0x2c3983 } else { 0x16bede },
                0x112655,
                2.,
            );
            self.line(
                shape(x + 1., h, &[[x + 10., h * 0.67, 14., s * 8.]]),
                0xbeffff,
                1.5,
                189,
            );
            for j in 0..7 {
                let q = j as f32;
                self.dot(
                    -7. + 3.2 * q,
                    s * (13. - q * 1.45 + wave),
                    1.15,
                    0xa0faff,
                    229,
                );
            }
        }
        self.fill(oval(4., 0., 15., 5.), 0x1a3884, 0x295ab2, 255);
        self.line(shape(-15., 0., &[[0., -2., 14., 0.]]), 0x5ca1ee, 1.6, 171);
        for s in [-1., 1.] {
            self.eye(16., s * 4.4, 2.65, m.feed, m.blink);
        }
    }
    fn puffer(&mut self, m: Pose, atlas: &mut Atlas) {
        let r = 16. + 10. * m.spell + 1.1 * m.beat.sin();
        let tail = 4. * m.beat.cos();
        self.shell(
            shape(
                -r + 3.,
                0.,
                &[
                    [-35., -23. + tail, -32., tail],
                    [-35., 20. + tail, -r + 3., 0.],
                ],
            ),
            0xffbe43,
            0xfe6316,
            0x75302b,
            2.4,
        );
        let root = self.tr;
        self.tr = local(root, 0., 0., 0., r / 20., r / 20.);
        atlas.stamp(self, 13, (-26, -26, 52, 52), |c| {
            let r = 20.;
            for j in 0..17 {
                let a = (j as f32 + 0.5) * TAU / 17.;
                let (y, x) = a.sin_cos();
                let k = r + 3.5;
                c.shell(
                    shape(
                        x * (r - 2.) - y * 2.4,
                        y * (r - 2.) + x * 2.4,
                        &[
                            [k * x, k * y, k * x, k * y],
                            [k * x, k * y, x * (r - 2.) + y * 2.4, y * (r - 2.) - x * 2.4],
                        ],
                    ),
                    0xffec92,
                    0xf1872b,
                    0x843924,
                    1.3,
                );
            }
            c.shell(oval(0., 0., r, r), 0xffec74, 0xf68215, 0x743545, 2.1);
            c.fill(
                oval(0., r * 0.46, r * 0.85, r * 0.52),
                0xffde87,
                0xfff9e7,
                255,
            );
            for (x, y) in [
                (-0.68, -0.26),
                (-0.3, -0.57),
                (0.09, -0.71),
                (-0.2, -0.13),
                (-0.7, 0.13),
                (-0.48, -0.35),
            ] {
                c.dot(x * r, y * r, 1.55, 0x973d32, 220);
            }

            c.line(
                shape(-13., -10., &[[-9., -16., -4., -16.]]),
                0xffffd9,
                1.8,
                215,
            );
        });
        self.tr = root;
        self.shell(
            oval(-7., 5., 7., 3. + m.beat.sin()),
            0xffca55,
            0xe96423,
            0xa04c29,
            1.3,
        );
        if m.turn.abs() < 0.64 {
            return;
        }
        self.eye(r * 0.48, -r * 0.22, 4.2, m.feed, m.blink);
        self.dot(r, 2., 3.3, 0xff996d, 255);
        self.dot(r, 2., 1.4 + m.feed, 0x80263c, 255);
    }
}

#[derive(Default)]
struct Gesture {
    at: Option<f32>,
    held: bool,
    queued: bool,
}
impl Gesture {
    fn launch(&mut self, t: f32, duration: f32) {
        self.held = true;
        if self.at.is_some_and(|at| t - at < duration) {
            self.queued = true;
        } else {
            self.at = Some(t);
            self.queued = false;
        }
    }
    fn age(&mut self, t: f32, d: f32) -> f32 {
        if let Some(at) = self.at {
            let a = t - at;
            if a >= d && (self.held || self.queued) {
                self.queued = false;
                self.at = Some(t);
                return 0.;
            }
            if a < d {
                return a;
            }
            self.at = None;
        }
        d
    }
}
#[derive(Default)]
pub struct Reef {
    atlas: Atlas,
    previous: Option<(f32, Pt)>,
    direction: f32,
    turn: f32,
    followers: [f32; 2],
    bank: f32,
    speed: f32,
    beat: f32,
    feed: Gesture,
    spell: Gesture,
    current: f32,
    wheel: f32,
    last_feed: Option<f32>,
    affection: Option<f32>,
    ripple: Option<f32>,
}
impl Reef {
    /// A settings button also arrives as a physical left click. Show just
    /// the chosen demonstration and never leave a synthetic button held.
    pub fn preview(&mut self, button: MouseButton, t: f32) {
        self.feed = Gesture::default();
        self.spell = Gesture::default();
        self.last_feed = None;
        self.affection = None;
        self.ripple = None;
        self.input(GlobalInput::MouseDown(button), t);
        self.input(GlobalInput::MouseUp(button), t);
    }
    pub fn interacting(&self) -> bool {
        self.feed.at.is_some() || self.spell.at.is_some() || self.current.abs() > 0.035
    }
    pub fn input(&mut self, event: GlobalInput, t: f32) {
        use GlobalInput::*;
        use MouseButton::*;
        match event {
            MouseDown(Left) => {
                if self
                    .last_feed
                    .is_some_and(|last| (0.0..=0.38).contains(&(t - last)))
                {
                    // Immediate response to a second tap, independent of the bite queue.
                    self.affection = Some(t);
                }
                self.last_feed = Some(t);
                self.feed.launch(t, 1.04);
            }
            MouseUp(Left) => self.feed.held = false,
            MouseDown(Right) => {
                self.ripple = Some(t);
                self.spell.launch(t, 1.48);
            }
            MouseUp(Right) => self.spell.held = false,
            Scroll { delta_y, delta_x } => {
                let spin = if delta_y.abs() >= delta_x.abs() {
                    delta_y
                } else {
                    delta_x
                };
                self.wheel = (self.wheel - spin / 48.).clamp(-1., 1.);
            }
            _ => {}
        }
    }
    pub fn draw(
        &mut self,
        out: &mut Layer,
        pos: Pt,
        scale: f32,
        dpi: f32,
        screen: (i32, i32),
        t: f32,
        yaw: f32,
        id: u8,
    ) {
        let id = if marine(id) { id } else { 14 };
        let (then, prev) = self.previous.replace((t, pos)).unwrap_or((t, pos));
        let dt = (t - then).clamp(0., 0.1);
        if self.direction == 0. {
            self.direction = if yaw.cos() >= 0. { 1. } else { -1. };
            self.turn = self.direction;
            self.followers = [self.turn; 2];
            self.beat = t * 4.;
        }
        let vx = (pos.0 - prev.0) / dt.max(0.001);
        let vy = (pos.1 - prev.1) / dt.max(0.001);
        if vx.abs() > 36. + vy.abs() * 0.13 {
            self.direction = vx.signum();
        }
        let damp = 1. - (-dt * 10.).exp();
        self.speed += ((vx.hypot(vy) / 680.).min(1.) - self.speed) * damp;
        self.bank += ((vy / 1100.).clamp(-0.47, 0.47) - self.bank) * damp;
        self.turn += (self.direction - self.turn).clamp(-dt * 6., dt * 6.);
        for (f, hz) in self.followers.iter_mut().zip([16., 10.]) {
            *f += (self.turn - *f) * (1. - (-dt * hz).exp());
        }
        // Impulses affect the water first, then the fish. No pose jumps on wheel steps.
        self.current += (self.wheel - self.current) * (1. - (-dt * 15.).exp());
        self.wheel *= (-dt * 3.2).exp();
        let feed_age = self.feed.age(t, 1.04);
        let spell_age = self.spell.age(t, 1.48);
        let whirl = pulse(spell_age, 0.44, 1.48);
        self.beat = (self.beat
            + dt * (4.2
                + 6. * self.speed
                + 4. * whirl
                + 6. * pulse(feed_age, 0.25, 0.98)
                + 4. * self.current.abs()))
        .rem_euclid(TAU * 50.);
        let k = scale * dpi;
        self.atlas.resize(k);
        let w = ((170. * k).ceil() as i32).clamp(1, screen.0);
        let h = ((142. * k).ceil() as i32).clamp(1, screen.1);
        out.width = w;
        out.height = h;
        let left = (pos.0 * dpi - w as f32 * 0.5).clamp(0., (screen.0 - w) as f32);
        let top = (pos.1 * dpi - h as f32 * 0.5).clamp(0., (screen.1 - h) as f32);
        out.x = left.round() as i32;
        out.y = top.round() as i32;
        out.bgra.resize((w * h * 4) as usize, 0);
        out.bgra.fill(0);
        let base = Transform::from_row(
            k,
            0.,
            0.,
            k,
            w as f32 / 2. + left - out.x as f32,
            h as f32 / 2. + top - out.y as f32,
        );
        let mut c = Canvas {
            p: PixmapMut::from_bytes(&mut out.bgra, w as u32, h as u32).unwrap(),
            tr: base,
        };
        let current = self.current;
        if let Some(q) = self
            .ripple
            .map(|start| (t - start) / 0.56)
            .filter(|q| (0.0..1.).contains(q))
        {
            let r = 17. + 50. * (1. - (1. - q).powi(2));
            c.line(
                oval(0., 0., r, r * 0.68),
                0x82eeff,
                2.5 - 1.9 * q,
                (210. * (1. - q)) as u8,
            );
        }
        if current.abs() > 0.035 {
            for side in [-1., 1.] {
                for index in 0..3 {
                    let f = (t * 1.05 + index as f32 / 3.).fract();
                    let a = (f * PI).sin() * current.abs();
                    let y = (f - 0.5) * 112. * current.signum();
                    let x = side * (48. + 7. * (f * TAU + side).sin());
                    c.bubble(x, y, 2. + a * 3., (220. * a) as u8);
                    c.glint(
                        x + 6. * side,
                        y - 4.,
                        1. + 3. * a,
                        0x84fdff,
                        (250. * a) as u8,
                    );
                }
            }
        }

        for i in 0..6 {
            let z = i as f32;
            let a = (t * 0.44 + z * 0.371).fract();
            let x =
                34. * (z * 5.3).sin() + 7. * (z + a * 5.).cos() - self.speed * self.turn * 23. * a;
            c.bubble(
                x,
                42. - 95. * a,
                1.2 + z % 3.,
                (150. * (PI * a).sin()) as u8,
            );
        }
        if whirl > 0.001 {
            for i in 0..3 {
                let z = i as f32;
                let r = 31. + 10. * z;
                let a = spell_age * 5.1 + z * 2.1;
                let tint = if id == 19 {
                    0xa973ff
                } else if id == 18 {
                    0xff8ddb
                } else {
                    0x68ecff
                };
                let mut path = PathBuilder::new();
                for j in 0..15 {
                    let angle = a + j as f32 * 0.12;
                    let (x, y) = (r * angle.cos(), r * 0.74 * angle.sin());
                    if j == 0 {
                        path.move_to(x, y)
                    } else {
                        path.line_to(x, y)
                    }
                    if j == 14 {
                        c.bubble(x, y, 3.5 + z, (235. * whirl) as u8);
                    }
                }
                c.line(path.finish().unwrap(), tint, 1.5, (190. * whirl) as u8);
            }
        }
        if id == 18 && whirl > 0.001 {
            for j in 0..6 {
                let a = j as f32 * TAU / 6. + spell_age * 1.8;
                let r = 24. + 30. * whirl;
                let (x, y) = (r * a.cos(), r * a.sin());
                c.fill(oval(x, y, 5., 5.), 0xffa9fa, 0x7de8ff, (110. * whirl) as u8);
                c.glint(x, y, 4., 0xffbfff, (255. * whirl) as u8);
            }
        }
        if id == 19 && whirl > 0.001 {
            for j in 0..9 {
                let a = j as f32 * 2.4;
                let r = 9. + 22. * spell_age;
                let s = 5. + 6. * (a.sin().abs());
                c.fill(
                    oval(r * a.cos(), r * a.sin(), s, s),
                    0x753bbc,
                    0x1f0c58,
                    (164. * whirl) as u8,
                );
            }
        }
        let school = [
            (23, -19., -23., 0.9),
            (24, -22., 23., 0.82),
            (22, 23., 0., 1.),
        ];
        let lagoon = [
            (18, -35., -22., 0.58),
            (20, 32., -23., 0.63),
            (17, -36., 19., 0.68),
            (21, 33., 21., 0.61),
            (19, 0., 0., 0.75),
        ];
        let single = [(id, 0., 0., if id == 20 { 1.28 } else { 1.45 })];
        let list: &[(u8, f32, f32, f32)] = match id {
            14 => &school,
            25 => &lagoon,
            _ => &single,
        };
        let mut bites = [(0., 0., 0., 0.); 5];
        for (j, &(kind, x, y, size)) in list.iter().enumerate() {
            let z = j as f32;
            let age = feed_age - z * 0.08;
            let food = pulse(age, 0.31, 0.70);
            let phase = t * 1.57 + z * 2.1;
            let beat = self.beat + z * 2.3;
            let turn = if id == 14 && j < 2 {
                self.followers[j]
            } else {
                self.turn
            };
            let facing = turn.signum();
            let bend = 1. - turn.abs();
            let s = if id == 14 { turn } else { 1. };
            let mut px = x * s + 4.3 * phase.sin() + food * if id == 25 { 4. } else { 10. } * turn;
            let mut py = y + 3.8 * (phase * 1.32).cos() + 4. * current;
            let mut angle = 0.10 * phase.cos() + self.bank * 0.78 + current * 0.2;
            let mut sy = 1.;
            let mut sx = 1.;
            if id == 14 {
                // Half-ellipse through a turn, then a full orbit for a secondary click.
                // The front fish passes between the other two on a separate depth plane.
                py += (z * 2. - 1.) * 8. * bend * if j < 2 { 1. } else { 0. };
                px += bend * (z - 1.) * 5.;
                let a = ease(spell_age / 1.48) * TAU;
                let (sin, cos) = a.sin_cos();
                (px, py) = (px * cos - py * sin, py * cos + px * sin);
                angle += 0.52 * (a * 2.).sin() * whirl;
            } else if id == 25 {
                // The octopus conducts the four outer swimmers in a loose figure eight.
                let sway = 0.41 * (spell_age * 6.6).sin() * whirl;
                let (sin, cos) = sway.sin_cos();
                (px, py) = (px * cos - py * sin, py * cos + px * sin);
                angle += sway;
                if kind == 19 {
                    sy += 0.15 * whirl;
                }
                if kind == 18 {
                    py -= 4. * beat.sin();
                }
            } else {
                match kind {
                    17 => {
                        angle += 0.27 * food * turn;
                        py -= food * 7.;
                    }
                    18 => {
                        py -= 13. * food + 4. * beat.sin();
                        sy += 0.05 * beat.sin();
                        angle *= 0.5;
                    }
                    19 => {
                        py -= 8. * whirl;
                        sy += 0.09 * food;
                        sx -= 0.07 * food;
                    }
                    20 => {
                        angle += 0.4 * whirl * turn;
                        sy -= 0.36 * whirl;
                        py -= 5. * food;
                    }
                    21 => {
                        px -= 12. * whirl * self.turn;
                        sy += 0.05 * food;
                    }
                    23 => {
                        // Blue tang darts along a figure eight.
                        let a = TAU * ease(spell_age / 1.48);
                        px += 21. * a.sin() * turn;
                        py -= 12. * (2. * a).sin();
                        angle -= 0.51 * (2. * a).cos() * whirl * turn;
                    }
                    24 => {
                        // The banner follows a slower bow, fluttering on the climb.
                        py += 12. * (spell_age * 6.).sin() * whirl;
                        angle += 0.62 * (spell_age * 5.).sin() * whirl * turn;
                        sx += 0.12 * whirl;
                    }
                    _ => {
                        let a = TAU * ease(spell_age / 1.48);
                        px += 15. * a.sin() * self.turn;
                        py -= 11. * (1. - a.cos());
                        angle -= 0.65 * a.sin() * self.turn;
                    }
                }
            }
            let front = matches!(kind, 18 | 19);
            if matches!(kind, 17 | 20) {
                angle += (1. - self.turn) * PI * 0.5;
            } else if !front {
                let side = (0.42 + 0.58 * (1. - bend)) * facing;
                sx *= side;
                angle += 0.06 * beat.sin() - 0.16 * food * turn;
            }
            let size = size * (1. + 0.035 * phase.cos());
            c.tr = local(base, px, py, angle, size * sx, size * sy);
            let blink = 1. - ease(1. - ((t * 0.22 + z * 0.29 + 0.15).fract() - 0.5).abs() / 0.024);
            let pose = Pose {
                t: t + z,
                beat,
                feed: food,
                spell: whirl,
                speed: self.speed,
                blink,
                turn,
            };
            match kind {
                17 => c.turtle(pose, &mut self.atlas),
                18 => c.jelly(pose, &mut self.atlas),
                19 => c.octopus(pose, &mut self.atlas),
                20 => c.manta(pose),
                21 => c.puffer(pose, &mut self.atlas),
                _ => c.fish(kind, pose, &mut self.atlas, turn),
            }
            if (21..=24).contains(&kind) && turn.abs() < 0.64 {
                c.tr = local(base, px, py, angle, size, size);
                c.head_on(kind, turn, pose);
            }
            let (mouth_x, mouth_y) = match kind {
                21..=24 if turn.abs() < 0.64 => (turn * 14. / sx, 2.),
                17 => (29., 3.),
                18 => (0., -2.),
                19 => (0., 1.),
                20 => (22., 0.),
                21 => (17. + 10. * whirl, 2.),
                _ => (21., 2.),
            };
            bites[j] = (
                px + size * (sx * mouth_x * angle.cos() - sy * mouth_y * angle.sin()),
                py + size * (sy * mouth_y * angle.cos() + sx * mouth_x * angle.sin()),
                age,
                turn,
            );
        }
        c.tr = base;
        for &(x, y, age, turn) in &bites[..list.len()] {
            if (0.0..0.34).contains(&age) {
                let f = 1. - ease(age / 0.34);
                let tx = (x + 14. * f * turn).clamp(-77., 77.);
                let ty = (y - 35. * f).max(-64.);
                let r = 1. + 2.6 * pulse(age, 0.1, 0.34);
                c.shell(oval(tx, ty, r, r), 0xfff195, 0xf47424, 0x8c431f, 1.3);
                c.dot(tx - 0.6, ty - 0.7, 0.8, 0xffffff, 255);
            } else if (0.34..0.70).contains(&age) {
                let f = (age - 0.34) / 0.36;
                for n in 0..4 {
                    let a = n as f32 * 1.57 + 0.37;
                    let r = 4. + 11. * f;
                    c.glint(
                        x + a.cos() * r,
                        y + a.sin() * r - 6. * f,
                        3. - 2. * f,
                        0xffb72e,
                        (255. * (1. - f)) as u8,
                    );
                }
            }
        }
        if let Some(q) = self
            .affection
            .map(|start| (t - start) / 0.97)
            .filter(|q| (0.0..1.).contains(q))
        {
            for n in [-1f32, 0., 1.] {
                let f = (q - 0.13 * n.abs()).max(0.);
                let size = pulse(f, 0.23, 0.84) * (1. - 0.25 * n.abs());
                if size < 0.01 {
                    continue;
                }
                c.tr = local(
                    base,
                    n * (13. + 16. * f) + 2. * (f * 9.).sin(),
                    -19. - 45. * f + n.abs() * 5.,
                    n * 0.28,
                    size,
                    size,
                );
                c.shell(
                    shape(
                        0.,
                        6.,
                        &[
                            [-12., -1., -6., -6.],
                            [-3., -8., 0., -4.],
                            [3., -8., 6., -6.],
                            [12., -1., 0., 6.],
                        ],
                    ),
                    0xffadc4,
                    0xff2463,
                    0x6d284d,
                    1.5,
                );
                c.dot(-3.8, -3.8, 1.25, 0xffffff, 236);
            }
            c.tr = base;
        }
        if whirl > 0.001 || current.abs() > 0.01 {
            let power = whirl.max(current.abs());
            for i in 0..12 {
                let z = i as f32;
                let a = z * 2.4 + spell_age * 3. + current;
                let r = 31. + (z % 4.) * 6.;
                let x = r * a.cos();
                let y = r * a.sin();
                if i % 2 == 0 {
                    c.glint(
                        x,
                        y,
                        2.5 + 1.8 * (3. * t + z).sin(),
                        if id == 18 { 0xff76ec } else { 0x54dbff },
                        (245. * power) as u8,
                    );
                } else {
                    c.bubble(x, y, 2. + z % 3., (240. * power) as u8);
                }
            }
        }
    }
}
impl Layer {
    pub fn reef(
        &mut self,
        pos: Pt,
        scale: f32,
        dpi: f32,
        screen: (i32, i32),
        t: f32,
        yaw: f32,
        id: u8,
        hit: f32,
    ) {
        let mut anim = Reef::default();
        if hit > 0. {
            anim.feed.at = Some(t - 0.28);
        }
        if hit < 0. {
            anim.spell.at = Some(t - 0.55);
        }
        anim.draw(self, pos, scale, dpi, screen, t, yaw, id);
    }
}

#[test]
fn reef_frames_survive_scale_and_clicks() {
    for scale in [0.35, 0.8, 1., 3.] {
        let mut distinct = std::collections::HashSet::new();
        for id in [14, 17, 18, 19, 20, 21, 22, 23, 24, 25] {
            let mut layer = Layer::default();
            for hit in [0., 1., -1.] {
                layer.reef((1919., 1079.), scale, 1.25, (1920, 1080), 1.8, 0., id, hit);
                assert!(layer.x + layer.width <= 1920 && layer.y + layer.height <= 1080);
                let n = layer.bgra.chunks_exact(4).filter(|v| v[3] > 128).count();
                assert!(
                    n as f32 >= 540. * (scale * 1.25).powi(2),
                    "{id} {scale} {n}"
                );
                assert!(
                    layer
                        .bgra
                        .chunks_exact(4)
                        .all(|v| v[..3].iter().all(|x| *x <= v[3]))
                );
                assert!(distinct.insert(layer.bgra.clone()));
            }
        }
    }
}

#[test]
fn gestures_respond_separately_and_settle_after_rapid_input() {
    use GlobalInput::*;
    use MouseButton::*;
    let mut reef = Reef::default();
    let mut layer = Layer::default();
    let paint = |reef: &mut Reef, layer: &mut Layer, t: f32| {
        reef.draw(layer, (480., 350.), 1., 1., (1280, 720), t, 0., 14);
    };
    paint(&mut reef, &mut layer, 0.);
    reef.input(MouseDown(Left), 0.01);
    reef.input(MouseUp(Left), 0.02);
    assert!(reef.spell.at.is_none() && reef.feed.at.is_some());
    reef.input(MouseDown(Left), 0.18);
    reef.input(MouseUp(Left), 0.19);
    assert_eq!(reef.affection, Some(0.18));
    for i in 0..64 {
        reef.input(MouseDown(Right), 0.2 + i as f32 * 0.001);
        reef.input(MouseUp(Right), 0.2 + i as f32 * 0.001);
    }
    assert!(reef.spell.queued && reef.feed.queued);
    reef.input(
        Scroll {
            delta_x: 0.,
            delta_y: 48.,
        },
        0.29,
    );
    assert_eq!(reef.current, 0.);
    paint(&mut reef, &mut layer, 0.3);
    assert!(reef.current < 0. && reef.current > -1.);
    for i in 4..42 {
        paint(&mut reef, &mut layer, i as f32 * 0.1);
    }
    assert!(!reef.interacting());
    reef.input(MouseDown(Right), 4.3);
    paint(&mut reef, &mut layer, 6.);
    assert!(reef.spell.held && reef.spell.at == Some(6.) && reef.feed.at.is_none());
}
