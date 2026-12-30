use super::*;
// Vertex-clustered 3D poses, baked from skin weights. Header, triangle indices
// and palette, neck/left/right weights, then signed 1/128-unit frame positions.
const DATA: &[u8] = include_bytes!("../goose.bin");
fn word(at: usize) -> usize {
    u16::from_le_bytes([DATA[at], DATA[at + 1]]) as usize
}
fn point(at: usize) -> Vec3 {
    let v = |a| word(a) as i16 as f32 / 128.;
    vec3(v(at), v(at + 2), v(at + 4))
}
fn clip(s: &RenderState) -> (usize, usize, f32) {
    use CatAction::*;
    let gait = s.gait_phase / TAU;
    match s.action {
        Purr360 => (276,65,s.action_progress.clamp(0.,1.)*64./65.),
        // Grip V2 frames 88..99 are stored at 264..275 so drag keeps its own clip.
        SpinFall => (264,12,(s.action_progress*12.).clamp(0.,1.)*(11./12.)),
        Walk => (32, 24, gait),
        Run => (56, 20, gait),
        Stretch => (76, 24, if s.gait == Idle { 0. } else { gait }),
        PawBoth => (212,32,s.action_progress.clamp(0.,1.)*31./32.),
        Meow => (100,32,s.action_progress.clamp(0.,1.)*31./32.),
        LieDown => (132,32,s.action_progress.clamp(0.,1.)*31./32.),
        Sleep => (163,1,0.),
        WakeUp => (132,32,(1.-(s.action_progress/0.36).clamp(0.,1.))*31./32.),
        Sit | Loading => (132,32,0.24),
        Roll => (164,48,s.roll_angle/TAU),
        _ => (
            0,
            32,
            if s.action == Idle {
                s.anim_time / 16.75
            } else {
                0.
            },
        ),
    }
}
impl Surface {
    pub(in crate::rig) fn goose(
        &mut self,
        pm: &mut Pixmap,
        b: &mut Skeleton,
        p: &Pose,
        s: &RenderState,
    ) -> Option<Vec2> {
        use CatAction::*;
        let nv = word(0);
        let nf = word(2);
        let weights = 4 + 8 * nf;
        let first = weights + nv * 3;
        let (base, num, t) = clip(s);
        let t = t.rem_euclid(1.) * num as f32;
        let idx = t as usize;
        let frame = |j| first + (base + j % num) * (nv + 1) * 6;
        let (a, c) = (frame(idx), frame(idx + 1));
        // Sprint and run have the same foot phase and topology.
        let chase=if s.action==Run {smooth((s.ground_speed-185.)/340.)}else{0.};
        // Three 30 Hz frames before spreading. Head and feet respond immediately.
        const WINGS:&[u8]=include_bytes!("../wing-mask.bin");
        let wing_chase=chase*smooth((s.anim_time-3./30.)/0.155);
        let stride=(nv+1)*6;
        let fast_a=first+(244+idx%20)*stride;
        let fast_c=first+(244+(idx+1)%20)*stride;
        let at=|i:usize|{
            let k=i*6;
            let pair=|x,y|point(x+k).lerp(point(y+k),t.fract());
            if chase<=0. {return pair(a,c);}
            let weight=if WINGS[i]!=0 {wing_chase}else{chase};
            if weight>=1. {pair(fast_a,fast_c)}
            else {pair(a,c).lerp(pair(fast_a,fast_c),weight)}
        };
        let turn = Mat3::from_rotation_y(FRAC_PI_2 - s.yaw);
        let roll = match s.action {
            
            SpinFall => Mat3::from_rotation_y(p.root.yaw+s.yaw-FRAC_PI_2),
            _ => Mat3::IDENTITY,
        };
        let phase = s.action_progress;
        let strike = matches!(s.action, PawLeft | PawRight);
        let reach = if strike {
            smooth((phase - 0.07) / 0.33) * (1. - smooth((phase - 0.47) / 0.40))
        } else {
            0.
        };
        let lift = if strike {
            smooth(phase / 0.22) * (1. - smooth((phase - 0.22) / 0.18))
        } else {
            0.
        };
        let leg = |side: usize| {
            if s.action == if side == 0 { PawLeft } else { PawRight } {
                vec3(
                    s.paw_offset.0 * reach,
                    19. * lift,
                    reach * (32. + s.paw_offset.1) + 6. * lift,
                )
            } else {
                Vec3::ZERO
            }
        };
        let world = |mut v: Vec3| {
            if s.action == Sleep {
                v.y *= 1. + 0.017 * (1. - (s.anim_time * 2.3).cos());
            }
            let pivot = Vec3::Y * 25.;
            turn * (roll * (v - pivot) + pivot) + Vec3::Y * s.lift
        };
        b.head = world(at(0));
        for i in 0..2 {
            b.legs[i].foot = world(vec3(if i == 0 { 10. } else { -10. }, 1., 7.) + leg(i));
        }
        if s.action==PawBoth {
            // Both impact markers track the bill, leaving both feet planted.
            b.legs[0].foot=world(vec3(2.,0.,65.));
            b.legs[1].foot=b.legs[0].foot;
        }
        // Blend in local space so a change of heading never twists the rig.
        let mut verts = Vec::with_capacity(nv);
        self.goose_pose.resize(nv, Vec3::ZERO);
        // Capture the actual wing pose on deceleration, even if the gait
        // changes twice (run -> walk -> idle) during the same landing.
        let moving_pose=matches!(s.action,Run|Walk|Idle);
        let continuous=self.goose_last.is_some_and(|(old,time)|matches!(old,Run|Walk|Idle)
            && (0.0..0.25).contains(&(s.total_time-time)));
        if !continuous || !moving_pose {
            self.touchdown=None;
            self.flight=0.;
        }
        if self.touchdown.is_none() && self.flight>0.025 && wing_chase+0.001<self.flight {
            self.landing_pose.clone_from(&self.goose_pose);
            self.touchdown=Some((s.total_time,self.flight));
        }
        self.flight=wing_chase;
        let mut settle=None;
        let mut resume=false;
        if let Some((start,opening))=self.touchdown {
            let u=((s.total_time-start)/0.38).clamp(0.,1.);
            let fold=smooth((u-0.30)/0.70);
            if wing_chase>opening*(1.-fold)+0.04 {
                resume=true;
                self.touchdown=None;
            }else if u>=1. {
                self.touchdown=None;
            }else{
                let lower=smooth(u/0.48);
                let rise=smooth((u-0.06)/0.86);
                settle=Some((lower,fold,rise));
            }
        }
        if let Some((old, prev)) = self
            .goose_last
            .filter(|(_, prev)| (0.0..0.15).contains(&(s.total_time - *prev)))
        {
            if resume || old != s.action || (s.action == Meow && s.anim_time < s.total_time-prev) {
                self.goose_transition.clone_from(&self.goose_pose);
                self.goose_blend = 1.;
            }
            let duration = if matches!(s.action,Meow|PawBoth){0.048} else if strike || s.action == Stretch {
                0.105
            } else {
                0.155
            };
            self.goose_blend = (self.goose_blend - (s.total_time - prev) / duration).max(0.);
        } else {
            self.goose_blend = 0.;
        }
        if settle.is_some(){self.goose_blend=0.;}
        self.goose_last = Some((s.action, s.total_time));
        for i in 0..nv {
            let w = |k: usize| DATA[weights + 3 * i + k] as f32 / 255.;
            let mut v = at(i + 1) + leg(0) * w(1) + leg(1) * w(2);
            v.z += reach * 9. * (1. - w(1) - w(2));
            if self.goose_blend > 0. {
                v = v.lerp(self.goose_transition[i], smooth(self.goose_blend));
            }
            if let Some((lower,fold,rise))=settle {
                let mut from=self.landing_pose[i];
                if WINGS[i+1]!=0 {
                    // Keep the shoulder attached while sweeping the tips down.
                    let span=((from.x.abs()-13.)/38.).clamp(0.,1.);
                    from.y+=(31.-from.y)*span*lower;
                    from.z-=5.*lower*span;
                    v=from.lerp(v,fold);
                }else{
                    let planted=(w(1)+w(2)).clamp(0.,1.);
                    v=from.lerp(v,rise+(smooth(lower)-rise)*planted);
                }
            }
            self.goose_pose[i] = v;
            let pos = world(v);
            verts.push(screen(pos).extend(project(pos).z));
        }
        self.field.fill(EMPTY);
        let shadow=if s.action==Purr360 {
            let feet=verts.len();
            debug_assert_eq!(feet,nv);
            let mut center=Vec3::ZERO;
            let mut n=0.;
            for (i,&v) in self.goose_pose.iter().enumerate(){
                if DATA[weights+3*i+1]>180 || DATA[weights+3*i+2]>180 {center+=v;n+=1.;}
            }
            if n>0. {center/=n;}
            center.y=4.;center
        }else{vec3(0.,4.,-5.)};
        self.shadow(world(shadow),19.,p);
        let dst = pm.data_mut();
        dst.fill(0);
        for i in 0..nf {
            let k = 4 + i * 8;
            let [a, b, c] = [0, 2, 4].map(|j| verts[word(k + j)]);
            let u = b - a;
            let v = c - a;
            let n = u.cross(v);
            if n.z.abs() < 0.001 {
                continue;
            }
            let lo = a.min(b).min(c).floor().max(Vec3::ZERO);
            let hi = a.max(b).max(c).ceil().min(Vec3::splat(SIDE as f32));
            let normal = n.normalize() * n.z.signum();
            let light = (0.915 + normal.dot(vec3(-0.07, -0.115, 0.035))).clamp(0.72, 1.04);
            let color = match word(k + 6) {
                1 => vec3(30., 25., 28.),
                2 => vec3(255., 127., 22.),
                _ => vec3(248., 250., 255.),
            } * light;
            let ink = [color.x as u8, color.y as u8, color.z as u8, 255];
            for y in lo.y as usize..hi.y as usize {
                for x in lo.x as usize..hi.x as usize {
                    let dx = x as f32 + 0.5 - a.x;
                    let dy = y as f32 + 0.5 - a.y;
                    let f = (dx * v.y - dy * v.x) / n.z;
                    let g = (dy * u.x - dx * u.y) / n.z;
                    if f < -0.001 || g < -0.001 || f + g > 1.001 {
                        continue;
                    }
                    let d = a.z + u.z * f + v.z * g;
                    let j = y * SIDE + x;
                    if d > self.field[j].depth {
                        self.field[j].depth = d;
                        dst[j * 4..j * 4 + 4].copy_from_slice(&ink);
                    }
                }
            }
        }
        for (i, px) in self.field.iter().enumerate() {
            if px.depth > -999. {
                continue;
            }
            let off = 4 * i;
            if i > 2 * SIDE
                && i + 2 * SIDE < self.field.len()
                && [1, SIDE, SIDE - 1, SIDE + 1, 2, SIDE * 2]
                    .iter()
                    .any(|&d| self.field[i - d].depth > -999. || self.field[i + d].depth > -999.)
            {
                dst[off..off + 4].copy_from_slice(&[102, 87, 79, 245]);
            } else {
                dst[off + 3] = (px.shadow * 255.) as u8;
            }
        }
        // Frontmost bill vertex in all 24 stretch poses, after the pose blend and yaw.
        const BILL_TIP:usize=1062;
        (s.action==Stretch).then(|| (verts[BILL_TIP].truncate()-CENTER)/DENSITY)
    }
}

#[cfg(test)]
mod timing_tests {
    use super::*;
    #[test]
    fn v2_fall_lands_then_holds(){
        let mut s=cat_core::CatWorld::new(Default::default()).snapshot();
        s.action=CatAction::SpinFall;
        for i in 0..12 {
            s.action_progress=i as f32/132.;
            let (base,n,t)=clip(&s);
            assert_eq!((base,n),(264,12));
            assert!((12.*t-i as f32).abs()<0.0001);
        }
        for p in [0.09,0.45,0.9,1.] {
            s.action_progress=p;
            assert_eq!(clip(&s).2*12.,11.);
        }
    }
}
