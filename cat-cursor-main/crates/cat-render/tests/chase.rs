use cat_core::{CatAction::*,CatWorld,CatCoat,RenderState};
use cat_render::rig::{ProceduralCatRig,RIG_TEX_SIZE};
#[test]
fn goose_chase_speed(){
 let mut sheet=image::RgbaImage::from_pixel(900,450,image::Rgba([231,241,248,255]));
 let mut rig=ProceduralCatRig::new();
 let mut heights=vec![];
 let mut widths=vec![];
 let n=RIG_TEX_SIZE as usize;
 for (row,yaw) in [0.,0.78,1.57,2.36,3.14,3.92,4.71,5.5].into_iter().enumerate(){
 for (j,speed) in [70.,220.,320.,400.,485.,640.].into_iter().enumerate(){
 let action=if j==0 {Walk}else{Run};
 for k in 0..5{
 let s=RenderState{coat:CatCoat::Goose,action,gait:action,yaw,anim_time:1.,ground_speed:speed,gait_phase:k as f32*1.25664,total_time:(row*30+j*5+k) as f32,..CatWorld::new(Default::default()).snapshot()};
 let bytes=rig.render_frame(&s);
 let mut lo=n;let mut hi=0;let mut bill=n;
 for (i,c) in bytes.chunks_exact(4).enumerate(){
 if c[3]>185{
 let (x,y)=(i%n,i/n);assert!(x>0&&y>0&&x<n-1&&y<n-1);lo=lo.min(x);hi=hi.max(x);
 if x>n/2+35 && c[0]>170 && c[2]<65 {bill=bill.min(y);}
 }}
 if k==0 && row==0 {assert!(bill<n); heights.push(bill);}
 if k==0 && row==2 {widths.push(hi-lo);}
 if k==0 && row<3{
 let im=image::RgbaImage::from_raw(n as u32,n as u32,bytes.to_vec()).unwrap();
 let a=image::imageops::resize(&im,180,180,image::imageops::FilterType::Triangle);
 image::imageops::overlay(&mut sheet,&a,150*j as i64-if row==0 {30}else{15},150*row as i64-20);
 }
 }
 }
 }
 if let Some(out)=std::env::var_os("CHASE_PNG"){sheet.save(out).unwrap();}
 assert!(heights[5]>heights[0]+65 && heights.windows(2).all(|a|a[1]>=a[0]),"{heights:?}");
 assert!(widths[5]>widths[0]*2,"{widths:?}");
}

#[test]
fn sprint_wing_delay_at_30hz(){
 let width=|age:f32| {
    let mut rig=ProceduralCatRig::new();
    let s=RenderState{coat:CatCoat::Goose,action:Run,gait:Run,yaw:std::f32::consts::FRAC_PI_2,
        ground_speed:600.,anim_time:age,total_time:age,..CatWorld::new(Default::default()).snapshot()};
    let n=RIG_TEX_SIZE as usize;
    let pixels=rig.render_frame(&s);
    let mut range=(n,0);
    for (i,p) in pixels.chunks_exact(4).enumerate(){
        if p[3]>200 {range.0=range.0.min(i%n);range.1=range.1.max(i%n);}
    }
    range.1-range.0
 };
 let resting=width(0.);
 for k in 1..=3 {assert_eq!(width(k as f32/30.),resting);}
 assert!(width(5./30.)>resting);
 assert!(width(8./30.)>2*resting);
}
