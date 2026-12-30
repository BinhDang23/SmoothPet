use cat_core::{CatAction::*, CatCoat, CatWorld, RenderState};
use cat_render::rig::{ProceduralCatRig,RIG_TEX_SIZE};
#[test]
fn land_and_accelerate(){
 let n=RIG_TEX_SIZE as usize;
 let mut sheet=image::RgbaImage::new(8*192,12*192);
 for (j,yaw) in [1.5708,0.,0.78].into_iter().enumerate(){
  let mut rig=ProceduralCatRig::new();
  let mut widths=vec![];
  for i in 0..32{
   let action=if i<15 || i>=29 {Run} else if i<18 {Walk}else{Idle};
   let age=match i{0..=14=>i,15..=17=>i-15,18..=28=>i-18,_=>i-29};
   let s=RenderState{coat:CatCoat::Goose,action,yaw,action_progress:0.,gait:action,gait_phase:i.min(18) as f32*0.9,ground_speed:if action==Run{620.}else{0.},anim_time:age as f32/30., total_time:i as f32/30.,..CatWorld::new(Default::default()).snapshot()};
   let bytes=rig.render_frame(&s);
   let mut lo=n;let mut hi=0;
   for (k,c) in bytes.chunks_exact(4).enumerate(){
    if c[3]>185{lo=lo.min(k%n);hi=hi.max(k%n);}
   }
   widths.push(hi-lo);
   if std::env::var_os("LANDING").is_some(){
    let im=image::RgbaImage::from_raw(n as u32,n as u32,bytes.to_vec()).unwrap();
    let a=image::imageops::resize(&im,192,192,image::imageops::FilterType::Triangle);
    image::imageops::replace(&mut sheet,&a,(i%8)*192,(i/8+j as i64*4)*192);
   }
  }
  if j==0 {
   assert!(widths[18]>widths[27]*2,"{widths:?}");
   assert!(widths[22]>widths[27] && widths[22]<widths[18],"{widths:?}");
   assert!(widths[27]<=widths[0]+4,"{widths:?}");
  }
 }
 if let Some(path)=std::env::var_os("LANDING"){sheet.save(path).unwrap();}
}
