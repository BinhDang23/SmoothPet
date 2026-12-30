use cat_core::{CatAction::*, CatCoat::*, CatWorld, RenderState};
use cat_render::rig::{ProceduralCatRig, RIG_TEX_SIZE};
#[test]
fn companions() {
    let mut sheet = image::RgbaImage::from_pixel(1000, 800, image::Rgba([241, 244, 248, 255]));
    let mut prev = Vec::new();
    for (row, coat) in [Dog, Hamster, Rabbit, Goose].into_iter().enumerate() {
        for (col, (action, yaw)) in [
            (Idle, 1.57),
            (Run, 0.36),
            (Loading, 1.08),
            (Sit, -2.3),
            (Meow, 1.6),
            (Roll, 0.),
            (Sleep, 1.),
            (PawBoth, 0.),
        ]
        .into_iter()
        .enumerate()
        {
            let mut rig = ProceduralCatRig::new();
            for i in 0..5 {
                let t = i as f32 / 5.;
                let state = RenderState {
                    coat,
                    action,
                    yaw,
                    action_progress: t,
                    gait_phase: t * 6.28,
                    roll_angle: t * 6.28,
                    total_time: t,
                    ..CatWorld::new(Default::default()).snapshot()
                };
                let rgba = rig.render_frame(&state);
                let n = RIG_TEX_SIZE as usize;
                assert!(rgba.chunks_exact(4).filter(|px| px[3] > 200).count() > 1000);
                assert!(
                    !rgba.chunks_exact(4).enumerate().any(|(k, px)| px[3] > 190
                        && (k % n == 0 || k % n == n - 1 || k / n == 0 || k / n == n - 1)),
                    "{coat:?} {action:?} {t}"
                );
                if i == 2 && col < 5 {
                    if col == 0 {
                        assert!(!prev.iter().any(|x: &Vec<u8>| x.as_slice() == rgba));
                        prev.push(rgba.to_vec());
                    }
                    let pic = image::RgbaImage::from_raw(RIG_TEX_SIZE, RIG_TEX_SIZE, rgba.to_vec())
                        .unwrap();
                    let pic = image::imageops::resize(
                        &pic,
                        224,
                        224,
                        image::imageops::FilterType::Triangle,
                    );
                    image::imageops::overlay(
                        &mut sheet,
                        &pic,
                        col as i64 * 200 - 12,
                        row as i64 * 200 - 12,
                    );
                }
            }
        }
    }
    if let Some(path) = std::env::var_os("PET_SHEET") {
        sheet.save(path).unwrap();
    }
}
