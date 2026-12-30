use cat_core::{CatAction::*, CatCoat, CatWorld, RenderState};
use cat_render::rig::{ProceduralCatRig,RIG_TEX_SIZE};
#[test]
fn preview_honk_and_rest(){
let dir=std::env::var_os("HONK_DIR");
let n=RIG_TEX_SIZE as usize;
for action in [LieDown,Meow,Sleep,WakeUp,PawBoth]{
 let mut sheet=image::RgbaImage::new(192*8,192*12);
 for (j,yaw) in [0.,0.76,1.57].into_iter().enumerate(){
 let mut rig=ProceduralCatRig::new();
 for i in 0..32 {
 let t=i as f32/31.;
 let s=RenderState{coat:CatCoat::Goose,action,yaw,action_progress:t,anim_time:t*if action==Meow{0.36}else{action.duration()},total_time:t*if action==Meow{0.36}else{action.duration()},..CatWorld::new(Default::default()).snapshot()};
 let bytes=rig.render_frame(&s);
 assert!(bytes.chunks_exact(4).filter(|p|p[3]>200).count()>1000);
 assert!(!bytes.chunks_exact(4).enumerate().any(|(i,p)|p[3]>190&&(i%n==0||i%n==n-1||i/n==0||i/n==n-1)),"{action:?} {j} {i}");
 if dir.is_some(){
 let im=image::RgbaImage::from_raw(n as u32,n as u32,bytes.to_vec()).unwrap();
 let a=image::imageops::resize(&im,192,192,image::imageops::FilterType::Triangle);
 image::imageops::replace(&mut sheet,&a,(i%8)*192,(i/8+j as i64*4)*192);
 }
 }
 }
 if let Some(ref d)=dir {sheet.save(std::path::Path::new(d).join(format!("{action:?}.png"))).unwrap();}
}
}
