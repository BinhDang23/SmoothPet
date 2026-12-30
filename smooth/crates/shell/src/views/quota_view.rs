// Draw the selected quota card using the same live windows as the bar.
fn quota_view(ui: &mut Ui, mut area: Rect, plan: &Plan, style: i32, now: i64) {
    use smooth_core::color::rgb;
    let c = ui.c;
    let vi = smooth_core::i18n::language_code()=="vi";
    let time = if ui.st.look.animations {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .map_or(0.,|t| (t.as_millis()%120000) as f32 /1000.)
    } else {0.};
    let entries:Vec<_>=plan.windows.iter().enumerate().map(|(index,w)|{
        let w=w.current(now);
        let used=(w.used/100.).clamp(0.,1.);
        let shown=ui.st.cfg.ai.shown(used);
        let color=match used {v if v>=0.9=>rgb(0xff697d),v if v>=0.7=>rgb(0xefbc58),_ if index%2==0=>rgb(0x81a4fa),_=>rgb(0x50cba5)};
        let reset=if w.resets_at==0 {String::new()} else if w.resets_at<=now {tr("just reset").into()} else {tr("resets in {}").replace("{}",&span(w.resets_at-now))};
        (window_name(&w),shown,color,reset,1.-used)
    }).collect();
    if style==3 && !entries.is_empty() {
        let sky=area.cut_top(58.).inset(0.,2.);
        ui.p.fill_gradient(sky,9.,&[(0.,rgb(0x171c3e)),(1.,rgb(0x393154))],false);
        for i in 0..9 {ui.p.circle(sky.x+12.+(i*37) as f32 % (sky.w-22.),sky.y+6.+(i*7%19) as f32,1.,rgb(0xc4cbe8));}
        ui.p.fill(rect(sky.x+5.,sky.bottom()-7.,sky.w-10.,5.),2.,rgb(0x43865e));
        let remaining=entries[0].4;
        let asleep=remaining<=0.1;
        let phase=time*if remaining>0.5 {0.8} else {0.35};
        let cat_x=if asleep {sky.cx()-16.} else {sky.x+10.+(sky.w-53.)*(0.5+0.5*phase.sin())};
        let rows = if asleep { &crate::pet::SLEEP[..] } else { &crate::pet::HEAD[..] };
        let legs=crate::pet::LEGS[((phase*6.) as usize)%2];
        let height=rows.len()+if asleep {0}else{2};
        for (j,row) in rows.iter().chain(legs.iter().take(if asleep {0}else{2})).enumerate() {
            for (i,k) in row.bytes().enumerate() {
                let col=match k {b'k'=>0x292a39,b'g'=>0xa9aec2,b'd'=>0x737991,b'w'=>0xfffcf6,b'p'=>0xff9cb7,b'y'=>0xffda74,b'e'=>0x54cb97,b'r'=>0xe56469,_=>continue};
                let dx=if !asleep && phase.cos()<0. {17-i} else {i};
                ui.p.fill(rect(cat_x+dx as f32*2.,sky.bottom()-7.-(height-j) as f32*2.,2.,2.),0.,rgb(col));
            }
        }
        if asleep {ui.text("z z",rect(cat_x+34.,sky.y+4.,30.,19.),11.,600,rgb(0xd8d7fc));}
        let msg=match (vi,asleep,remaining>0.5) {(true,true,_)=>"Mèo ngủ chờ hồi lượt",(true,false,true)=>"Mèo đang chạy",(true,false,false)=>"Mèo đi chậm",(false,true,_)=>"Sleeping until reset",(false,false,true)=>"Cat on the run",_=>"Taking it slowly"};
        ui.text(msg,area.cut_top(30.),13.,600,c.text);
    }
    for pair in entries.chunks(2) {
        let mut row=if style==2 {area.cut_top(124.)} else if style==0 {area.cut_top(118.)} else {area};
        let glasses=row.columns(pair.len(),8.);
        if style==0 {
            let dial=row.cut_left(108.);
            for (i,(_,value,color,_,_)) in pair.iter().enumerate() {
                ui.p.ring(dial.cx(),dial.cy(),if i==0 {31.} else {44.},7.,*value,*color,c.track);
            }
            ui.center(&percent(pair[0].1),dial,15.,700,c.text);
            row.cut_left(7.);
        }
        for (index,(label,value,color,reset,_)) in pair.iter().enumerate() {
            let number=percent(*value);
            match style {
                1|3=>{
                    let mut line=area.cut_top(if style==1 {56.} else {35.});
                    let mut header=line.cut_top(24.);
                    ui.right(reset,header.cut_right((header.w*0.48).min(160.)),11.,400,c.dim);
                    ui.text(&format!("{label}  {number}"),header,13.,600,c.text);
                    if style==1 {
                        let gap=2.;let width=(line.w-19.*gap)/20.;
                        for i in 0..20 {
                            let seg=rect(line.x+i as f32*(width+gap),line.y+1.,width,19.);
                            ui.p.fill(seg,3.,c.track);
                            let fill=(*value*20.-i as f32).clamp(0.,1.);
                            if fill>0. {ui.p.fill(rect(seg.x,seg.y,width*fill,seg.h),2.,*color);}
                        }
                    }
                }
                2=>{
                    let glass=glasses[index].inset(1.,5.);
                    ui.p.fill_gradient(glass,12.,&[(0.,rgb(0x323442)),(1.,rgb(0x151722))],false);
                    let tank=glass.inset(5.,5.);
                    let steps=(tank.w/2.).ceil() as usize;
                    for j in 0..steps {
                        let x=j as f32*tank.w/steps as f32;
                        let wave=(x*0.038+time*1.4).sin()*4.*(4.*value*(1.-value));
                        let h=(tank.h*value+wave).clamp(0.,tank.h);
                        if h>0. {ui.p.fill(rect(tank.x+x,tank.bottom()-h,tank.w/steps as f32+0.15,h),0.,color.alpha(0.62));}
                    }
                    ui.p.stroke(glass,12.,1.,c.dim.alpha(0.5));
                    let mut caption=glass.center(glass.w-12.,66.);
                    ui.p.fill(caption,9.,rgb(0x171923).alpha(0.52));
                    ui.center(&number,caption.cut_top(28.),22.,700,rgb(0xffffff));
                    ui.center(label,caption.cut_top(18.),12.,600,rgb(0xffffff));
                    ui.center(reset,caption,10.5,400,rgb(0xf0f1f8));
                }
                _=>{
                    let mut label_area=row.cut_top(56.);
                    ui.text(label,label_area.cut_top(17.),11.5,400,c.dim);
                    ui.text(&number,label_area.cut_top(22.),20.,700,*color);
                    ui.text(reset,label_area,11.,400,c.dim);
                }
            }
        }
    }
}
