use super::Layer;
#[derive(Default)]
pub struct Room {
    /// Goose pond instead of the cat room.
    pub pond: bool,
    /// Where the goose floats, in the same pixels as the scene.
    pub swimmer: Option<(f32, f32)>,
    pub habitat: u8,
    built_habitat: u8,
    built_pond: bool,
    /// Low power: no moving sunlight or dust in the room.
    pub still: bool,
    original: Option<image::RgbaImage>,
    base: Layer,
    frame: Layer,
}
impl Room {
    pub fn draw(&mut self, x: i32, y: i32, w: i32, t: f32) -> &mut Layer {
        let h = if self.pond {
            (w * 897 + 876) / 1752
        } else {
            (w * 418 + 313) / 626
        };
        if self.built_habitat != self.habitat
            || self.base.width != w
            || self.built_pond != self.pond
        {
            if self.built_habitat != self.habitat || self.built_pond != self.pond {
                self.original = None;
            }
            self.built_habitat = self.habitat;
            self.built_pond = self.pond;
            let file: &[u8] = if self.habitat == 2 {
                include_bytes!("../aquarium.png")
            } else if self.habitat == 1 {
                include_bytes!("../kennel.png")
            } else if self.pond {
                include_bytes!("../pond.png")
            } else {
                include_bytes!("../room.png")
            };
            let img = self
                .original
                .get_or_insert_with(|| image::load_from_memory(file).unwrap().into_rgba8());
            let mut data = image::imageops::resize(
                &*img,
                w as u32,
                h as u32,
                image::imageops::FilterType::Triangle,
            )
            .into_raw();
            let r = if self.pond { 1. } else { w as f32 * 0.054 };
            for (i, p) in data.chunks_exact_mut(4).enumerate() {
                let (a, b) = (i as i32 % w, i as i32 / w);
                let dx = (r - a.min(w - 1 - a) as f32 - 0.5).max(0.);
                let dy = (r - b.min(h - 1 - b) as f32 - 0.5).max(0.);
                let alpha = (r + 0.5 - dx.hypot(dy)).clamp(0., 1.);
                p.swap(0, 2);
                for v in p {
                    *v = (*v as f32 * alpha).round() as u8;
                }
            }
            self.base = Layer {
                x,
                y,
                width: w,
                height: h,
                bgra: data,
            };
        }
        let frame = &mut self.frame;
        // Reuse the pixel allocation even when the fish move every frame.
        frame.width = self.base.width;
        frame.height = self.base.height;
        frame.bgra.clone_from(&self.base.bgra);
        frame.x = x;
        frame.y = y;
        if self.pond {
            if let Some((sx, sy)) = self.swimmer {
                for ring in 0..2 {
                    let q = (t * 0.8 + ring as f32 * 0.5).fract();
                    let rx = w as f32 * (0.045 + 0.05 * q);
                    for i in 0..72 {
                        let a = i as f32 / 72. * std::f32::consts::TAU;
                        let pos = (sx + a.cos() * rx, sy + a.sin() * rx * 0.3);
                        frame.disc(
                            pos,
                            w as f32 * 0.003,
                            1.,
                            1.,
                            [1.; 4],
                            [1.; 4],
                            0.7 * (1. - q),
                        );
                    }
                }
            }
            return frame;
        }
        if self.still {
            return frame;
        }
        let sun = 0.32 + 0.095 * (t * 0.62).sin();
        for (j, row) in frame.bgra.chunks_exact_mut(w as usize * 4).enumerate() {
            let v = j as f32 / h as f32;
            let center = sun + v * 0.32;
            // Shade only the narrow sunbeam. Keep the rest as one memcpy.
            let first=((center-0.15)*w as f32).max(0.) as usize;
            let last=(((center+0.15)*w as f32).ceil() as usize).min(w as usize);
            let falloff=46.08*(1.-v*v);
            let step=1./(w as f32*0.15);
            let mid=center*w as f32;
            for (i,p) in row[4*first..4*last].chunks_exact_mut(4).enumerate() {
                if p[3]<255 { continue; }
                let light=1.-((i+first) as f32-mid).abs()*step;
                let f=(light*light*falloff+0.5) as i32;
                for (b,c) in p.iter_mut().zip([189,246,255]) {
                    *b=(*b as i32+(((c-*b as i32)*f+128)>>8)) as u8;
                }
            }
        }
        for i in 0..23 {
            let f = i as f32;
            let q = (t * (0.045 + 0.015 * (f * 3.2).sin()) + f * 0.618).fract();
            let u = 0.19 + 0.56 * (f * 0.379).fract() + 0.03 * (t * 0.76 + f).sin();
            let pos = (
                x as f32 + u * w as f32,
                y as f32 + (0.77 - 0.74 * q) * h as f32,
            );
            let a = (q * std::f32::consts::PI).sin() * (0.57 + 0.29 * (t * 1.7 + f).cos());
            frame.disc(
                pos,
                w as f32 * (0.003 + 0.0015 * f.sin()),
                1.,
                1.,
                [1., 1., 0.9, 1.],
                [1., 0.94, 0.64, 0.25],
                a,
            );
        }
        frame
    }
}
