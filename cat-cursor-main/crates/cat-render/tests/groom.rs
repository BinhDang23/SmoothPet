use cat_core::{CatAction::*, CatCoat, CatWorld, RenderState};
use cat_render::rig::{ProceduralCatRig, RIG_TEX_SIZE};

#[test]
fn seated_grooming() {
    let n = RIG_TEX_SIZE as u32;
    let mut sheet = image::RgbaImage::new(6 * 144, 2 * 144);
    for (row, coat) in [CatCoat::Orange, CatCoat::Black].into_iter().enumerate() {
        let mut rig = ProceduralCatRig::new();
        for (j, t) in [0., 0.3, 0.426, 0.64, 0.71, 0.8].into_iter().enumerate() {
            let s = RenderState {
                coat,
                action: Sit,
                gait: Idle,
                yaw: 0.62,
                action_progress: t,
                anim_time: 8. + t * 6.,
                total_time: 8. + t * 6.,
                ..CatWorld::new(Default::default()).snapshot()
            };
            let im = image::RgbaImage::from_raw(n, n, rig.render_frame(&s).to_vec()).unwrap();
            assert!(im.pixels().filter(|p| p[3] > 150).count() > 500);
            let pic = image::imageops::resize(&im, 240, 240, image::imageops::FilterType::Triangle);
            let crop = image::imageops::crop_imm(&pic, 48, 51, 144, 144).to_image();
            image::imageops::replace(&mut sheet, &crop, j as i64 * 144, row as i64 * 144);
        }
    }
    if let Some(dir) = std::env::var_os("GROOM_DIR") {
        let mut bg = image::RgbaImage::from_pixel(864, 288, image::Rgba([204, 157, 119, 255]));
        image::imageops::overlay(&mut bg, &sheet, 0, 0);
        bg.save(std::path::PathBuf::from(dir).join("RoomV4-Groom.png"))
            .unwrap();
    }
}
