//! Stream the real overlay over the aquarium to stdout as 1000x668 BGRA, 60 Hz.
//! In a command shell, pipe to ffmpeg -f rawvideo -pixel_format bgra -s 1000x668 -r 60 -i - -pix_fmt yuv420p showcase.mp4
use cat_core::{GlobalInput::*, MouseButton::*};
use cat_render::layer::{Layer, reef::Reef, room::Room};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut room = Room::default();
    room.habitat = 2;
    let mut fg = Layer::default();
    for group in [vec![14], vec![18, 19, 21], vec![25]] {
        let mut cast: Vec<_> = group.iter().map(|_| Reef::default()).collect();
        for frame in 0..300 {
            let t = frame as f32 / 60.;
            let bg = room.draw(0, 0, 1000, t);
            assert_eq!(bg.height, 668);
            for (i, (&id, animal)) in group.iter().zip(cast.iter_mut()).enumerate() {
                let (x, y, k) = if group.len() == 1 {
                    (
                        500. + 110. * (t * 1.26 - 1.24).sin(),
                        324. + 23. * (t * 2.).sin(),
                        3.0,
                    )
                } else {
                    (
                        226. + i as f32 * 274.,
                        330. + 22. * (t * 1.7 + i as f32).sin(),
                        2.5,
                    )
                };
                let event = match (group[0], frame) {
                    (14, 22) | (14, 39) | (18, 32) | (25, 27) => Some(MouseDown(Left)),
                    (14, 25) | (14, 43) | (18, 36) | (25, 32) => Some(MouseUp(Left)),
                    (14, 151) | (18, 101) | (25, 102) => Some(MouseDown(Right)),
                    (14, 157) | (18, 219) | (25, 106) => Some(MouseUp(Right)),
                    (25, 204 | 209 | 215 | 220) => Some(Scroll {
                        delta_x: 0.,
                        delta_y: 48.,
                    }),
                    (25, 242 | 248 | 254) => Some(Scroll {
                        delta_x: 0.,
                        delta_y: -48.,
                    }),
                    _ => None,
                };
                if let Some(e) = event {
                    animal.input(e, t);
                }
                animal.draw(&mut fg, (x, y), k, 1., (1000, 668), t, 0., id);
                for (row, src) in fg.bgra.chunks_exact(fg.width as usize * 4).enumerate() {
                    let at = ((fg.y as usize + row) * 1000 + fg.x as usize) * 4;
                    for (p, d) in src
                        .chunks_exact(4)
                        .zip(bg.bgra[at..at + src.len()].chunks_exact_mut(4))
                    {
                        if p[3] == 0 {
                            continue;
                        }
                        let inv = 255 - p[3] as u16;
                        for ch in 0..4 {
                            d[ch] = p[ch].saturating_add(((d[ch] as u16 * inv + 127) / 255) as u8);
                        }
                    }
                }
            }
            out.write_all(&bg.bgra)?;
        }
    }
    out.flush()
}
