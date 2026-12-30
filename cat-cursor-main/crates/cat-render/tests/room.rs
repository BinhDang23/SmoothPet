use cat_core::{CatAction::*, CatCoat, CatWorld, RenderState};
use cat_render::{
    layer::room::Room,
    rig::{ProceduralCatRig, RIG_TEX_SIZE},
};
#[test]
fn sun_and_cat() {
    let mut scene = Room::default();
    let first = scene.draw(0, 0, 310, 0.).clone();
    assert_eq!(first.bgra[3], 0);
    assert_eq!(first.height, 207);
    assert_ne!(first.bgra, scene.draw(0, 0, 310, 2.).bgra);
    let Some(dir) = std::env::var_os("ROOM_DIR") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let n = RIG_TEX_SIZE as u32;
    let mut sheet = image::RgbaImage::new(8 * 224, 20 * 224);
    let mut rig = ProceduralCatRig::new();
    for i in 0..160 {
        let (action, u, duration) = if i < 16 {
            (Walk, i as f32 / 16., std::f32::consts::TAU / 15.)
        } else if i < 36 {
            (LieDown, (i - 16) as f32 / 20., 1.45)
        } else if i >= 64 {
            (Sit, (i - 64) as f32 / 96., 9.6)
        } else {
            (Sleep, (i - 36) as f32 / 28., 3.6)
        };
        let s = RenderState {
            coat: CatCoat::Black,
            action,
            gait: if i < 16 { Walk } else { Idle },
            yaw: if i >= 64 {
                std::f32::consts::FRAC_PI_2
            } else if i < 16 {
                0.
            } else if i < 36 {
                2.15 * (u * 3.).min(1.)
            } else {
                2.15
            },
            gait_phase: u * std::f32::consts::TAU,
            action_progress: if i >= 64 { (u * 2.4).fract() } else { u },
            anim_time: u * duration,
            total_time: i as f32 / 15.,
            ..CatWorld::new(Default::default()).snapshot()
        };
        let im = image::RgbaImage::from_raw(n, n, rig.render_frame(&s).to_vec()).unwrap();
        let pic = image::imageops::resize(&im, 224, 224, image::imageops::FilterType::Triangle);
        image::imageops::replace(&mut sheet, &pic, (i % 8) * 224, (i / 8) * 224);
        if i == 48 {
            let mut data = first.bgra.clone();
            for p in data.chunks_exact_mut(4) {
                p.swap(0, 2);
            }
            let mut base = image::RgbaImage::from_raw(310, 207, data).unwrap();
            let cat =
                image::imageops::resize(&pic, 272, 272, image::imageops::FilterType::Triangle);
            image::imageops::overlay(&mut base, &cat, 7, -33);
            base.save(dir.join("check-room.png")).unwrap();
        }
    }
    sheet.save(dir.join("wait-sheet.png")).unwrap();
}
