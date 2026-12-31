//! Capture the actual overlay as a looping APNG without installing the app.
use cat_core::{
    GlobalInput::{MouseDown, MouseUp},
    MouseButton::{Left, Right},
};
use cat_render::layer::{Layer, reef::Reef};
fn main() {
    let mut reef = Reef::default();
    let mut layer = Layer::default();
    let mut out = png::Encoder::new(
        std::io::BufWriter::new(std::fs::File::create("Reef-actions.png").unwrap()),
        340,
        284,
    );
    out.set_color(png::ColorType::Rgba);
    out.set_depth(png::BitDepth::Eight);
    out.set_animated(120, 0).unwrap();
    out.set_frame_delay(1, 30).unwrap();
    let mut out = out.write_header().unwrap();
    for frame in 0..120 {
        let t = frame as f32 / 30.;
        let event = match frame {
            12 => Some(MouseDown(Left)),
            14 => Some(MouseUp(Left)),
            57 => Some(MouseDown(Right)),
            59 => Some(MouseUp(Right)),
            _ => None,
        };
        if let Some(e) = event {
            reef.input(e, t);
        }
        reef.draw(&mut layer, (520., 360.), 2., 1., (1080, 720), t, 0., 14);
        for p in layer.bgra.chunks_exact_mut(4) {
            p.swap(0, 2);
            let a = p[3] as u32;
            if a > 0 && a < 255 {
                for c in &mut p[..3] {
                    *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
                }
            }
        }
        if matches!(frame, 20 | 77) {
            image::save_buffer(
                format!("gesture-{frame}.png"),
                &layer.bgra,
                340,
                284,
                image::ColorType::Rgba8,
            )
            .unwrap();
        }
        out.write_image_data(&layer.bgra).unwrap();
    }
    out.finish().unwrap();
}
