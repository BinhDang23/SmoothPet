use cat_core::{CatWorld, CatAction, GlobalInput};
use cat_render::rig::{ProceduralCatRig, RIG_TEX_SIZE};
#[test]
fn seated_loading_angles() {
    let mut sheet = image::RgbaImage::from_pixel(1000, 450, image::Rgba([245,245,245,255]));
    let mut firsts=Vec::new();
    for (i,angle) in [-135f32,-90.,-45.,180.,0.].into_iter().enumerate(){
        let mut world=CatWorld::new(Default::default());
        world.push_input(GlobalInput::PointerMove{x:500.,y:350.});
        world.preview_loading(angle.to_radians());
        let mut rig=ProceduralCatRig::new();
        let mut initial=None;
        for frame in 0..32 {
            world.step(0.1);
            let s=world.snapshot();
            if frame<31 {assert_eq!(s.action,CatAction::Loading);}
            let rgba=rig.render_frame(&s);
            if frame==2 {initial=Some(rgba.to_vec());firsts.push(rgba.to_vec());}
            if frame==20 {assert_ne!(rgba,initial.as_ref().unwrap().as_slice());}
            if let Some(row)=[2,9,21].iter().position(|f|*f==frame){
                let img=image::RgbaImage::from_raw(RIG_TEX_SIZE,RIG_TEX_SIZE,rgba.to_vec()).unwrap();
                let img=image::imageops::resize(&img,224,224,image::imageops::FilterType::Triangle);
                image::imageops::overlay(&mut sheet,&img,200*i as i64-12,150*row as i64-38);
            }
        }
    }
    for (i,f) in firsts.iter().enumerate(){assert!(!firsts[..i].contains(f));}
    if let Some(path)=std::env::var_os("CAT_SHEET"){sheet.save(path).unwrap();}
}
