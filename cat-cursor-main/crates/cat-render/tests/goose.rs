use cat_core::{CatAction::*, CatCoat, CatWorld, RenderState};
use cat_render::rig::{ProceduralCatRig, RIG_TEX_SIZE};
#[test]
fn goose_actions() {
    let mut sheet = image::RgbaImage::from_pixel(960, 720, image::Rgba([232, 239, 246, 255]));
    for (j, action) in [Idle, Walk, Run, Stretch, PawLeft, Loading]
        .into_iter()
        .enumerate()
    {
        for i in 0..8 {
            let t = i as f32 / 10.;
            let s = RenderState {
                coat: CatCoat::Goose,
                action,
                yaw: if i == 7 {
                    1.57
                } else if i == 6 {
                    -0.75
                } else {
                    0.28
                },
                action_progress: t,
                anim_time: t * 3.,
                gait: Walk,
                gait_phase: t * 6.28,
                ..CatWorld::new(Default::default()).snapshot()
            };
            let mut rig = ProceduralCatRig::new();
            let bytes = rig.render_frame(&s);
            assert!(bytes.chunks_exact(4).filter(|p| p[3] > 200).count() > 1400);
            let im =
                image::RgbaImage::from_raw(RIG_TEX_SIZE, RIG_TEX_SIZE, bytes.to_vec()).unwrap();
            let small =
                image::imageops::resize(&im, 199, 199, image::imageops::FilterType::Triangle);
            image::imageops::overlay(&mut sheet, &small, i * 120 - 40, j as i64 * 120 - 45);
        }
    }
    if let Some(path) = std::env::var_os("GOOSE_SHEET") {
        sheet.save(path).unwrap();
    }
}
