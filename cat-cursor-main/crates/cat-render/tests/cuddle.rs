use cat_core::{CatAction::*,CatWorld,CatCoat,RenderState};
use cat_render::rig::{ProceduralCatRig,RIG_TEX_SIZE};
#[test]
fn cuddle_and_flatten(){
 let dir=std::env::var_os("CUDDLE_DIR");
 let n=RIG_TEX_SIZE as usize;
 for action in [Purr360,SpinFall]{
 let mut sheet=image::RgbaImage::new(8*208,8*208);
 for (j,yaw) in [0.,0.7854,1.5708,2.3562,3.14159,3.927,4.7124,5.4978].into_iter().enumerate(){
 let mut rig=ProceduralCatRig::new();
 for i in 0..64 {
 if j!=0 && i%4!=0 {continue;}
 let t=i as f32/63.;
 let s=RenderState{coat:CatCoat::Goose,action,yaw,action_progress:t,anim_time:t*action.duration(),total_time:t*action.duration(),..CatWorld::new(Default::default()).snapshot()};
 let bytes=rig.render_frame(&s);
 assert!(bytes.chunks_exact(4).filter(|p|p[3]>190).count()>1200);
 assert!(!bytes.chunks_exact(4).enumerate().any(|(i,p)|p[3]>190&&(i%n==0||i%n==n-1||i/n==0||i/n==n-1)),"{action:?} {j} {i}");
 if j==0 && dir.is_some(){
 let im=image::RgbaImage::from_raw(n as u32,n as u32,bytes.to_vec()).unwrap();
 let a=image::imageops::resize(&im,208,208,image::imageops::FilterType::Triangle);
 image::imageops::replace(&mut sheet,&a,(i%8)*208,(i/8)*208);
 }
 }
 }
 if let Some(ref d)=dir {sheet.save(std::path::Path::new(d).join(format!("{action:?}.png"))).unwrap();}
 }
}
