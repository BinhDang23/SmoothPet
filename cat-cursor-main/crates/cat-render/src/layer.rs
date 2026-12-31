//! Windows presentation uses the same rig and placement as the GPU renderer.
//! Only the rectangular union of visible layers is sent to the compositor.
use super::{DotStyle, Frame, ProceduralCatRig, RIG_TEX_SIZE, SafeArea, SkinSource};
use cat_core::{DotMode, ELEV_SIN, MODEL_SCALE, RenderState};

#[derive(Default, Clone)]
pub struct Layer {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub bgra: Vec<u8>,
}

pub mod reef;
impl Layer {
    pub fn school(&mut self,pos:(f32,f32),scale:f32,dpi:f32,screen:(i32,i32),time:f32,yaw:f32){
        self.reef(pos,scale,dpi,screen,time,yaw,14,0.);
    }

    fn over(&mut self, x: i32, y: i32, rgb: [f32; 3], a: f32) {
        let (x, y) = (x - self.x, y - self.y);
        if a <= 0. || x < 0 || y < 0 || x >= self.width || y >= self.height {
            return;
        }
        let i = ((y * self.width + x) * 4) as usize;
        let a = a.clamp(0., 1.);
        for (dst, src) in self.bgra[i..i + 4]
            .iter_mut()
            .zip([rgb[2], rgb[1], rgb[0], 255.])
        {
            *dst = (src.clamp(0., 255.) * a + *dst as f32 * (1. - a)).round() as u8;
        }
    }

    fn disc(
        &mut self,
        pos: (f32, f32),
        radius: f32,
        stroke: f32,
        aspect: f32,
        fill: [f32; 4],
        rim: [f32; 4],
        alpha: f32,
    ) {
        let pad = radius + stroke + 2.;
        let l = self.x.max((pos.0 - pad).floor() as i32);
        let t = self.y.max((pos.1 - pad).floor() as i32);
        for y in t..(self.y + self.height).min((pos.1 + pad).ceil() as i32) {
            for x in l..(self.x + self.width).min((pos.0 + pad).ceil() as i32) {
                let dx = x as f32 + 0.5 - pos.0;
                let dy = (y as f32 + 0.5 - pos.1) / aspect;
                let d = dx.hypot(dy);
                let slope = (dx.hypot(dy / aspect) / d.max(0.001)).max(1.);
                let inner = ((radius - d) / slope + 0.5).clamp(0., 1.);
                let outer = ((radius - d) / slope + stroke + 0.5).clamp(0., 1.);
                for (c, w) in [(fill, inner), (rim, outer - inner)] {
                    self.over(
                        x,
                        y,
                        [255. * c[0], 255. * c[1], 255. * c[2]],
                        alpha * c[3] * w,
                    );
                }
            }
        }
    }
}

pub mod ball;
pub struct CpuCat {
    pub taskbar: bool,
    pub toy: Option<ball::Ball>,
    rig: ProceduralCatRig,
    safe: SafeArea,
    skin: SkinSource,
    layer: Layer,
}

impl CpuCat {
    pub fn breed(&mut self, id: u8) {
        self.rig.breed(id);
    }
    pub fn new(skin: SkinSource) -> Self {
        Self {
            taskbar: false,
            toy: None,
            rig: ProceduralCatRig::new(),
            safe: SafeArea::default(),
            skin,
            layer: Layer::default(),
        }
    }
    pub fn reload_skin(&mut self, skin: SkinSource) {
        self.skin = skin;
        self.rig.reset_motion();
        self.safe.reset_motion();
    }
    pub fn draw(
        &mut self,
        s: &RenderState,
        dot: &DotStyle,
        scale: f32,
        dpi: f32,
        screen: (i32, i32),
    ) -> &Layer {
        let scale = scale.clamp(if self.taskbar { 0.12 } else { 0.35 }, 3.);
        let (w, h) = screen;
        let mut rect = [w, h, 0, 0];
        let mut include = |x: f32, y: f32, rx: f32, ry: f32| {
            rect[0] = rect[0].min((x - rx - 2.).floor() as i32);
            rect[1] = rect[1].min((y - ry - 2.).floor() as i32);
            rect[2] = rect[2].max((x + rx + 2.).ceil() as i32);
            rect[3] = rect[3].max((y + ry + 2.).ceil() as i32);
        };
        let cat = s.show_cat && s.has_cursor;
        let toy = self.toy.filter(|_| cat);
        if let Some(b) = toy {
            let pad = 3.1 * b.radius(scale) * dpi;
            include(b.pos.0 * dpi, b.pos.1 * dpi, pad, pad);
        }
        let pointer = toy.is_none() && s.show_dot && s.has_cursor && s.dot_alpha > 0.005;
        let mut sprite = None;
        if cat {
            let (pixels, stride, rows, uv, flip, bounds) = match &self.skin {
                SkinSource::ProceduralVector => {
                    let (data, b) = self.rig.draw_pixels(s, scale, false);
                    (data, RIG_TEX_SIZE, RIG_TEX_SIZE, [0., 0., 1., 1.], false, b)
                }
                SkinSource::ExternalSprite(a) => {
                    let f = a.meta.resolve_state(s);
                    (
                        a.rgba.as_slice(),
                        a.width,
                        a.height,
                        [f.u0, f.v0, f.u1, f.v1],
                        f.flip_x,
                        Frame::External {
                            width: a.meta.frame_width,
                            height: a.meta.frame_height,
                        },
                    )
                }
            };
            let ([cx, cy], [sx, sy]) = if self.taskbar && matches!(bounds, Frame::Rig { .. }) {
                use crate::rig::{GROUND_Y, RIG_LOGICAL_SIZE};
                (
                    [
                        s.cat_pos.0,
                        s.cat_pos.1 + (0.5 * RIG_LOGICAL_SIZE - GROUND_Y) * scale,
                    ],
                    [scale * RIG_LOGICAL_SIZE; 2],
                )
            } else {
                self.safe
                    .place((w as f32 / dpi, h as f32 / dpi), s, scale, bounds)
            };
            let crop = match bounds {
                Frame::Rig { first, end, .. } => Some((first, end)),
                _ => None,
            };
            include(cx * dpi, cy * dpi, sx * dpi / 2., sy * dpi / 2.);
            sprite = Some((
                pixels,
                stride,
                rows,
                uv,
                flip,
                crop,
                (cx - sx / 2.) * dpi,
                (cy - sy / 2.) * dpi,
                sx * dpi,
                sy * dpi,
            ));
            for &((x, y), _, size) in s.ripples.iter().flatten() {
                let r = 44. * size * scale * MODEL_SCALE * dpi + 4. * dpi;
                include(x * dpi, y * dpi, r, r);
            }
        }
        let p = (s.cursor_pos.0 * dpi, s.cursor_pos.1 * dpi);
        if pointer {
            let r = (dot.radius.max(1.) * 2. + dot.stroke_width.max(0.)) * dpi;
            include(p.0, p.1, r, r);
        }
        let out = &mut self.layer;
        out.x = rect[0].clamp(0, w - 1);
        out.y = rect[1].clamp(0, h - 1);
        out.width = (rect[2].min(w) - out.x).max(1);
        out.height = (rect[3].min(h) - out.y).max(1);
        out.bgra.clear();
        out.bgra
            .resize(out.width as usize * out.height as usize * 4, 0);
        if let Some(b) = toy {
            b.paint(out, scale, dpi);
        }
        if let Some((data, sw, sh, uv, flip, crop, l, t, sx, sy)) = sprite {
            for &((x, y), prog, size) in s.ripples.iter().rev().flatten() {
                let fade = 1. - prog;
                let r = (42. - 34. * fade.powi(3)) * size * scale * MODEL_SCALE * dpi;
                let stroke = (0.5 + 2.5 * fade) * dpi;
                out.disc(
                    (x * dpi, y * dpi),
                    r - stroke / 2.,
                    stroke,
                    ELEV_SIN,
                    [0., 0., 0., 0.07],
                    [0.965, 0.965, 0.953, 1.],
                    fade,
                );
            }
            // Limit interpolation to the non-transparent texels plus a filter halo.
            let (mut x0, mut y0, mut x1, mut y1) = (l, t, l + sx, t + sy);
            if let Some((a, b)) = crop {
                x0 = l + (a[0] as f32 - 1.) * sx / sw as f32;
                y0 = t + (a[1] as f32 - 1.) * sy / sh as f32;
                x1 = l + (b[0] as f32 + 1.) * sx / sw as f32;
                y1 = t + (b[1] as f32 + 1.) * sy / sh as f32;
            }
            for y in (y0.floor() as i32).max(0)..(y1.ceil() as i32).min(h) {
                for x in (x0.floor() as i32).max(0)..(x1.ceil() as i32).min(w) {
                    let mut u = ((x as f32 + 0.5 - l) / sx).clamp(0., 0.999999);
                    let v = ((y as f32 + 0.5 - t) / sy).clamp(0., 0.999999);
                    if flip {
                        u = 1. - u;
                    }
                    let fx = (uv[0] + (uv[2] - uv[0]) * u) * sw as f32;
                    let fy = (uv[1] + (uv[3] - uv[1]) * v) * sh as f32;
                    let sample = |a: i32, b: i32| {
                        let i = 4
                            * (b.clamp(0, sh as i32 - 1) as usize * sw as usize
                                + a.clamp(0, sw as i32 - 1) as usize);
                        let q = &data[i..i + 4];
                        let alpha = q[3] as f32 / 255.;
                        if crop.is_some() {
                            return [q[0] as f32, q[1] as f32, q[2] as f32, alpha];
                        }
                        [
                            q[0] as f32 * alpha,
                            q[1] as f32 * alpha,
                            q[2] as f32 * alpha,
                            alpha,
                        ]
                    };
                    let c = if matches!(&self.skin, SkinSource::ProceduralVector) {
                        let (a, b) = (fx - 0.5, fy - 0.5);
                        let (i, j) = (a.floor() as i32, b.floor() as i32);
                        let (f, g) = (a - i as f32, b - j as f32);
                        let mut c = [0.; 4];
                        for (q, k) in [
                            (sample(i, j), (1. - f) * (1. - g)),
                            (sample(i + 1, j), f * (1. - g)),
                            (sample(i, j + 1), (1. - f) * g),
                            (sample(i + 1, j + 1), f * g),
                        ] {
                            for n in 0..4 {
                                c[n] += q[n] * k;
                            }
                        }
                        c
                    } else {
                        sample(fx as i32, fy as i32)
                    };
                    if c[3] > 0.
                        && x >= out.x
                        && y >= out.y
                        && x < out.x + out.width
                        && y < out.y + out.height
                    {
                        let i = 4 * ((y - out.y) * out.width + x - out.x) as usize;
                        for (dst, v) in
                            out.bgra[i..i + 4]
                                .iter_mut()
                                .zip([c[2], c[1], c[0], 255. * c[3]])
                        {
                            *dst = (v + *dst as f32 * (1. - c[3]) + 0.5) as u8;
                        }
                    }
                }
            }
        }

        if pointer {
            let radius = dot.radius.max(1.) * dpi;
            if s.dot_mode == DotMode::Smart {
                for (k, a) in [(1.875, 0.10), (1.5, 0.18), (1.125, 0.32)] {
                    out.disc(
                        p,
                        radius * k,
                        0.,
                        1.,
                        [0.24, 0.24, 0.23, a],
                        [0.; 4],
                        s.dot_alpha,
                    );
                }
            } else {
                out.disc(
                    p,
                    radius,
                    dot.stroke_width.max(0.) * dpi,
                    1.,
                    dot.fill_rgba,
                    dot.stroke_rgba,
                    s.dot_alpha,
                );
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cat_core::{CatCoat, CatWorld, GlobalInput, PhysicsParams};
    #[test]
    fn transparent_corners_and_premultiplied_coats() {
        let mut world = CatWorld::new(PhysicsParams::default());
        world.push_input(GlobalInput::PointerMove { x: 500., y: 300. });
        world.step(0.016);
        let mut cpu = CpuCat::new(SkinSource::ProceduralVector);
        for coat in CatCoat::ALL {
            world.coat = coat;
            let l = cpu.draw(
                &world.snapshot(),
                &DotStyle::default(),
                1.,
                1.,
                (1920, 1080),
            );
            assert!(l.width < 400 && l.height < 400);
            assert_eq!(&l.bgra[..4], &[0; 4]);
            assert!(l.bgra.chunks_exact(4).any(|p| p[3] > 200));
            assert!(
                l.bgra
                    .chunks_exact(4)
                    .all(|p| p[..3].iter().all(|v| *v <= p[3]))
            );
        }
    }
}

pub mod room;

#[cfg(test)]
mod variants52 {
    use super::*;
    #[test]
    fn school_and_coats_are_distinct_at_the_screen_edge() {
        let mut world = cat_core::CatWorld::new(Default::default());
        world.coat = cat_core::CatCoat::Dog;
        world.push_input(cat_core::GlobalInput::PointerMove { x: 1918., y: 1079. });
        world.step(0.016);
        let mut images = std::collections::HashSet::new();
        for kind in 11..=16 {
            let mut cpu = CpuCat::new(SkinSource::ProceduralVector);
            cpu.breed(kind);
            let mut l = cpu
                .draw(
                    &world.snapshot(),
                    &DotStyle::default(),
                    0.35,
                    1.,
                    (1920, 1080),
                )
                .clone();
            if kind == 14 {
                l.school((1918., 1079.), 0.35, 1., (1920, 1080), 0.2, 0.);
            }
            assert!(l.x + l.width <= 1920 && l.y + l.height <= 1080);
            assert!(l.bgra.chunks_exact(4).filter(|p| p[3] > 128).count() > 65);
            assert!(images.insert(l.bgra));
        }
    }
    #[test]
    fn habitats_and_ball_materials_have_distinct_frames() {
        let mut room = room::Room::default();
        let mut rooms = std::collections::HashSet::new();
        for habitat in [0, 1, 2] {
            room.habitat = habitat;
            assert!(rooms.insert(room.draw(0, 0, 320, 0.5).bgra.clone()));
        }
        let mut toys = std::collections::HashSet::new();
        for style in [0, 1, 2, 3, 4, 10, 11,12,13] {
            let mut l = Layer {
                x: 0,
                y: 0,
                width: 96,
                height: 96,
                bgra: vec![0; 96 * 96 * 4],
            };
            ball::Ball {
                pos: (48., 48.),
                options: [style, 2, 1],
                angle: 0.3,
                alpha: 1.,
                ..Default::default()
            }
            .paint(&mut l, 1., 1.);
            assert!(toys.insert(l.bgra));
        }
    }
}
