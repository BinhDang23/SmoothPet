use cat_core::{CatAction::*, CatCoat, CatWorld, RenderState};
use cat_render::rig::{ProceduralCatRig, RIG_TEX_SIZE};
#[test]
fn directional_frames() {
    let path = std::env::var_os("EXPORT_GOOSE");
    let mut rig = ProceduralCatRig::new();
    for (action, count) in [
        (Idle, 32),
        (Walk, 24),
        (Run, 20),
        (Stretch, 18),
        (PawLeft, 12),
        (PawRight, 12),
        (PawBoth, 12),
        (Loading, 16),
        (Meow, 6),
    ] {
        let mut sheet = image::RgbaImage::new(160 * count, 160 * 8);
        for dir in 0..8 {
            for frame in 0..count {
                if path.is_none() && frame != count / 2 {
                    continue;
                }
                let t = frame as f32 / count as f32;
                let s = RenderState {
                    coat: CatCoat::Goose,
                    action,
                    yaw: dir as f32 * std::f32::consts::FRAC_PI_4,
                    action_progress: t,
                    anim_time: t * if action == Idle { 16.75 } else { 9. },
                    total_time: frame as f32,
                    gait: Walk,
                    gait_phase: t * std::f32::consts::TAU * if action == Stretch { 1. } else { 2. },
                    ..CatWorld::new(Default::default()).snapshot()
                };
                let bytes = rig.render_frame(&s);
                let n = RIG_TEX_SIZE as usize;
                assert!(
                    !bytes.chunks_exact(4).enumerate().any(|(i, p)| p[3] > 190
                        && (i % n == 0 || i % n == n - 1 || i / n == 0 || i / n == n - 1)),
                    "{action:?} {dir} {frame}"
                );
                if path.is_some() {
                    let im = image::RgbaImage::from_raw(RIG_TEX_SIZE, RIG_TEX_SIZE, bytes.to_vec())
                        .unwrap();
                    let small = image::imageops::resize(
                        &im,
                        160,
                        160,
                        image::imageops::FilterType::Triangle,
                    );
                    image::imageops::overlay(&mut sheet, &small, 160 * frame as i64, 160 * dir);
                }
            }
        }
        if let Some(ref p) = path {
            sheet
                .save(std::path::Path::new(p).join(format!("{action:?}.png")))
                .unwrap();
        }
    }
}
