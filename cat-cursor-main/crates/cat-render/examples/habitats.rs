//! Render the V5.3 gallery with the Windows CPU renderer.
use cat_render::{
    DotStyle, SkinSource,
    layer::{CpuCat, Layer, room::Room},
};
fn main() {
    let mut world = cat_core::CatWorld::new(Default::default());
    world.coat = cat_core::CatCoat::Dog;
    world.push_input(cat_core::GlobalInput::PointerMove { x: 300., y: 300. });
    world.step(0.016);
    let mut state = world.snapshot();
    state.has_cursor = true;
    state.show_cat = true;
    state.show_dot = false;
    let mut room = Room::default();
    let mut cpu = CpuCat::new(SkinSource::ProceduralVector);
    for (habitat, path) in [(1, "kennel.png"), (1, "puppies.png"), (2, "aquarium.png"), (2,"marine.png")] {
        room.habitat = habitat;
        let bg = room.draw(0, 0, 626, 1.);
        if habitat == 1 {
            for (i, (x, y, yaw)) in [(159., 315., 1.06), (312., 338., 1.6), (465., 315., 2.15)]
                .into_iter()
                .enumerate()
            {
                cpu.breed(if path == "puppies.png" {
                    [15, 12, 16][i]
                } else {
                    i as u8 + 11
                });
                state.cat_pos = (x, y);
                state.yaw = yaw;
                let pet = cpu.draw(&state, &DotStyle::default(), 1.45, 1., (626, 418));
                paint_cat(bg, pet, None);
            }
        } else if path=="marine.png" {
            for (j,id) in [14,17,18,19,20,21].into_iter().enumerate(){
                let mut layer=Layer::default();
                layer.reef((110.+(j%3) as f32*199.,110.+(j/3) as f32*179.),if j==0{1.42}else{1.8},1.,(626,418),1.23,0.,id,0.);
                paint_cat(bg,&layer,None);
            }
        } else {
            let mut fish = Layer::default();
            fish.school((313., 200.), 2.7, 1., (626, 418), 1.2, 0.);
            paint_cat(bg, &fish, None);
        }
        let mut pixels = bg.bgra.clone();
        for p in pixels.chunks_exact_mut(4) {
            p.swap(0, 2);
            let a = p[3] as u32;
            if a > 0 && a < 255 {
                for c in &mut p[..3] {
                    *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
                }
            }
        }
        image::save_buffer(
            path,
            &pixels,
            bg.width as u32,
            bg.height as u32,
            image::ColorType::Rgba8,
        )
        .unwrap();
    }
}
fn paint_cat(room: &mut Layer, cat: &Layer, water: Option<i32>) {
    for y in cat.y.max(room.y)
        ..(cat.y + cat.height)
            .min(room.y + room.height)
            .min(water.unwrap_or(i32::MAX))
    {
        for x in cat.x.max(room.x)..(cat.x + cat.width).min(room.x + room.width) {
            let src = ((y - cat.y) * cat.width + x - cat.x) as usize * 4;
            let dst = ((y - room.y) * room.width + x - room.x) as usize * 4;
            let inv = 255 - cat.bgra[src + 3] as u16;
            if inv == 255 {
                continue;
            }
            for c in 0..4 {
                room.bgra[dst + c] = cat.bgra[src + c]
                    .saturating_add(((room.bgra[dst + c] as u16 * inv + 127) / 255) as u8);
            }
        }
    }
}
