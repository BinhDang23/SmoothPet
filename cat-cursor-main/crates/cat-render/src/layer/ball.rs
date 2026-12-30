use super::Layer;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ball {
    pub pos: (f32, f32),
    pub angle: f32,
    pub tail: f32,
    pub alpha: f32,
    pub options: [u8; 3],
}
impl Ball {
    pub fn radius(&self, scale: f32) -> f32 {
        [10., 14., 19.][self.options[2].min(2) as usize] * scale
    }
    pub fn paint(&self, out: &mut Layer, scale: f32, dpi: f32) {
        let [style, tint, _] = self.options;
        if (5..10).contains(&style) {
            return;
        }
        let base = [
            [237., 165., 30.],
            [244., 88., 88.],
            [249., 130., 185.],
            [145., 105., 232.],
            [55., 151., 242.],
            [37., 195., 168.],
            [150., 202., 49.],
            [236., 239., 248.],
        ][tint.min(7) as usize];
        let r = self.radius(scale) * dpi;
        let (x, y) = (self.pos.0 * dpi, self.pos.1 * dpi);
        let alpha = self.alpha;
        let (s, c) = self.angle.sin_cos();
        let edge = (r * 0.12).max(1.);
        out.disc(
            (x + r * 0.12, y + r * 0.95),
            r * 0.94,
            0.,
            0.23,
            [0.12, 0.08, 0.16, 0.16],
            [0.; 4],
            alpha,
        );
        if style == 0 {
            let (dy, dx) = self.tail.sin_cos();
            let n = (r * 3.).ceil() as usize;
            for pass in 0..2 {
                for i in 0..=n {
                    let t = i as f32 / n as f32;
                    let a = r * (0.79 + 1.75 * t);
                    let b = r * 0.13 * (t * 11. + self.angle * 0.55).sin();
                    let ink = if pass == 0 { [255.; 3] } else { base };
                    let w = edge * (if pass == 0 { 1.25 } else { 0.63 });
                    let px = x + dx * a - dy * b;
                    let py = y + dy * a + dx * b;
                    for j in (py - w - 1.) as i32..=(py + w + 1.) as i32 {
                        for k in (px - w - 1.) as i32..=(px + w + 1.) as i32 {
                            let d = (j as f32 + 0.5 - py).hypot(k as f32 + 0.5 - px);
                            out.over(k, j, ink, (w + 0.5 - d).clamp(0., 1.) * alpha);
                        }
                    }
                }
            }
        }
        let pad = r + edge + 1.;
        for j in (y - pad) as i32..=(y + pad) as i32 {
            for i in (x - pad) as i32..=(x + pad) as i32 {
                let a = (i as f32 + 0.5 - x) / r;
                let b = (j as f32 + 0.5 - y) / r;
                let d = a.hypot(b);
                if d > 1. + (edge + 0.5) / r {
                    continue;
                }
                let u = a * c + b * s;
                let v = b * c - a * s;
                let z = (1. - d * d).max(0.).sqrt();
                let shade = (0.71 + 0.31 * z - 0.13 * a - 0.18 * b).clamp(0.50, 1.18);
                let mut rgb = base;
                let white = [255., 252., 240.];
                let dark = [49., 39., 49.];
                match style {
                    0 => {
                        let w = if v < 0.43 * u - 0.12 {
                            v - 0.47 * u + 0.34 * u * u
                        } else if u > 0.22 {
                            u + v * 0.38 - 0.22 * v * v
                        } else {
                            v + 0.55 * u + 0.32 * u * u
                        };
                        let f = (w * 22.).cos();
                        rgb = base.map(|k| k * (0.92 + 0.10 * f) + f.max(0.).powi(3) * 34.);
                    }
                    1 => {
                        if u.abs() < 0.054
                            || v.abs() < 0.054
                            || (u.abs() - 0.55 - 0.38 * v * v).abs() < 0.052
                        {
                            rgb = dark;
                        }
                    }
                    2 => {
                        if (v.abs() - 0.68 + 0.58 * u * u).abs() < 0.087 {
                            rgb = white;
                        }
                    }
                    3 => {
                        let k = (v.atan2(u) + 3.15) * 3.;
                        if k.sin() > 0. {
                            rgb = white;
                        }
                        if d < 0.19 {
                            rgb = base;
                        }
                    }
                    12 => {
                        // Rotating dark pentagonal panels, with thin seams.
                        let a=v.atan2(u)*5.;
                        let front=d<0.30+0.035*a.cos();
                        let panel=d>0.70-0.11*a.cos() && a.cos()>-0.35;
                        rgb=if front||panel{dark}else if a.cos()>0.993||d>0.93{[162.,164.,177.]}else{white};
                    }
                    13 => {
                        let glimmer=(u*3.4+v*2.6).sin()*0.5+0.5;
                        rgb=if d<0.41+0.16*(5.*v.atan2(u)).cos(){[255.,240.,141.]}
                            else{[100.+95.*glimmer,85.+93.*z,230.]};
                    }
                    10 => {let wave=(v*8.+(u*4.).sin()*1.8).sin().abs();rgb=if wave<0.21 {white}else{[95.+65.*z,155.+70.*z,214.+35.*z]};}
                    11 => {if (u*5.).sin()*(v*6.).cos()>0.2 {rgb=white;}}
                    _ => {
                        if (u + 0.3).hypot(v + 0.38) < 0.19
                            || (u - 0.41).hypot(v - 0.23) < 0.22
                            || (u + 0.46).hypot(v - 0.56) < 0.16
                            || (u - 0.53).hypot(v + 0.62) < 0.14
                        {
                            rgb = white;
                        }
                    }
                }
                let glint = if style != 0 {
                    ((0.25 - (a + 0.36).hypot(b + 0.46)) * 3.).max(0.) * 105.
                } else {
                    0.
                };
                let inner = ((1. - d) * r + 0.5).clamp(0., 1.);
                let rim = if tint == 7 {
                    [110., 120., 148.]
                } else {
                    [255.; 3]
                };
                for k in 0..3 {
                    rgb[k] = rim[k] * (1. - inner) + (rgb[k] * shade + glint).min(255.) * inner;
                }
                out.over(i, j, rgb, alpha * ((1. - d) * r + edge + 0.5).clamp(0., 1.));
            }
        }
    }
}
#[test]
fn ball_styles() {
    let mut sheet = image::RgbaImage::new(640, 400);
    let mut unique = std::collections::HashSet::new();
    for style in 0..5 {
        for tint in 0..8 {
            let mut layer = Layer {
                x: 0,
                y: 0,
                width: 80,
                height: 80,
                bgra: [247, 240, 234, 255].repeat(6400),
            };
            Ball {
                pos: (40., 36.),
                options: [style, tint, 1],
                alpha: 1.,
                angle: 0.3,
                tail: 2.1,
            }
            .paint(&mut layer, 1.36, 1.);
            assert!(unique.insert(layer.bgra.clone()));
            for p in layer.bgra.chunks_exact_mut(4) {
                p.swap(0, 2);
            }
            let img = image::RgbaImage::from_raw(80, 80, layer.bgra).unwrap();
            image::imageops::overlay(&mut sheet, &img, tint as i64 * 80, style as i64 * 80);
        }
    }
    if let Some(path) = std::env::var_os("BALL_SHEET") {
        sheet.save(path).unwrap();
    }
}
