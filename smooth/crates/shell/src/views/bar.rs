//! The bar: the islands and the pill at rest.
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_compose::Align;
use smooth_core::agents::Phase;
use smooth_core::bluetooth::{rings, DeviceKind};
use smooth_core::color::{Color, Palette};
use smooth_core::config::{Ai, Count, Detail, DiskShows, Edge, Island, Percentage, Status, Symbol};
use smooth_core::date::{countdown, minutes, Date};
use smooth_core::feeds::Sky;
use smooth_core::i18n::{plural, span, tr};
use smooth_core::{rect, Rect};

pub const H: f32 = 40.0;
pub const PILL_H: f32 = 46.0;
pub const SLOT: f32 = 42.0;
/// The sprite of the mark, among those of the apps.
const START: &str = "start:";
/// The picture of a screenshot in the pill.
const SHOT_H: f32 = 34.0;
const SHOT_GAP: f32 = 6.0;
pub const SHOT_ROUND: f32 = 10.0;
pub const CODE_SIZE: (f32, f32) = (400.0, 196.0);

/// Lays things out from left to right. Without a painter it only measures.
struct Flow<'u, 'a, 'p> {
    ui: Option<&'u mut Ui<'a, 'p>>,
    sh: &'u Shared,
    c: Palette,
    x: f32,
    h: f32,
}
impl<'a, 'p> Flow<'_, 'a, 'p> {
    fn add(&mut self, w: f32, f: impl FnOnce(&mut Ui<'a, 'p>, Rect)) {
        let r = rect(self.x, 0.0, w, self.h);
        if let Some(ui) = &mut self.ui {
            f(ui, r);
        }
        self.x += w;
    }
    fn gap(&mut self, w: f32) {
        self.x += w;
    }
    fn text(&mut self, s: &str, size: f32, weight: u16, col: Color) {
        self.sized(s, s, size, weight, col);
    }
    /// Text in the space `like` would take, so that the island does not twitch with every digit.
    fn sized(&mut self, s: &str, like: &str, size: f32, weight: u16, col: Color) {
        let w = self.wide(s, size, weight).max(self.wide(like, size, weight)).ceil() + 1.0;
        let sh = self.sh;
        self.add(w, |ui, r| {
            // Each in the middle of the island, two sizes next to each other could be a pixel apart. What is bigger stands alone.
            let up = if size < 14.0 { sh.baseline(s, size, weight) - sh.baseline("0", 13.0, 400) } else { 0.0 };
            ui.text(s, r.offset(0.0, -up), size, weight, col)
        });
    }
    fn wide(&self, s: &str, size: f32, weight: u16) -> f32 {
        self.sh.measure(s, size, weight, None).0
    }
    fn icon(&mut self, glyph: char, size: f32, col: Color) {
        self.add(size + 2.0, |ui, r| ui.p.icon(glyph, r, size, col));
    }
}

pub fn size(st: &State, sh: &Shared, ctx: Ctx, i: Island) -> (f32, f32) {
    let h = if i == Island::Pill { pill_height(st) } else { H };
    let mut f = Flow { ui: None, sh, c: st.pal, x: 0.0, h };
    island(&mut f, st, ctx, i);
    (f.x.ceil(), h)
}
pub fn pill_height(st: &State) -> f32 {
    match st.pill() {
        Pill::Toast => 62.0,
        _ => PILL_H,
    }
}
pub fn draw(ui: &mut Ui, i: Island) {
    ui.c = crate::surface::bar_palette(ui.st);
    let (st, ctx, c, h) = (ui.st, ui.ctx, ui.c, ui.p.area().h);
    finish(ui, ui.p.area());
    let sh = ui.p.shared();
    if let Some(whole) = whole(st, i) {
        let a = ui.p.area();
        let s = ui.spot(a, &whole.0, a.h / 2.0, whole.1);
        s.alt = Act::Open(What::Menu(if i == Island::Pill { Menu::Running(0) } else { Menu::Bar }));
        s.detail = detail(st, i);
        s.take = st.shot.map(|s| s.id).filter(|_| i == Island::Pill && st.pill() == Pill::Shot);
        s.tip = match i {
            // A number alone says neither which limit it is nor whether that much is used or left.
            Island::Ai => Some(s.detail.clone()).filter(|d| !d.is_empty()),
            Island::ShowDesktop => Some(s.label.clone()),
            _ => None,
        };
    }
    island(&mut Flow { ui: Some(ui), sh, c, x: 0.0, h }, st, ctx, i);
}

/// The meters that need no new picture while what they say stays the same.
pub fn meters(st: &State) -> [(u32, String); 3] {
    use super::topic::*;
    [(MEMORY, Island::Memory), (DISKS, Island::Disk), (TRAFFIC, Island::Network)].map(|(t, i)| (t, detail(st, i)))
}
/// What an island says, in words.
fn detail(st: &State, i: Island) -> String {
    let s = &st.stats;
    match i {
        Island::Memory if s.mem_total > 0 => format!("{}, {}", percent(s.mem_used as f32 / s.mem_total as f32), bytes(s.mem_used)),
        Island::Cpu => percent(s.cpu),
        Island::Disk => s.disks.first().map_or(String::new(), |d| match st.cfg.bar.disk {
            DiskShows::Free => format!("{}: {}", d.letter, tr("{} free").replace("{}", &bytes(d.free))),
            DiskShows::Activity => format!("{}: {}", d.letter, tr("{} active").replace("{}", &percent(d.busy))),
        }),
        Island::Network => format!("{} {}, {} {}", tr("Download"), speed(s.down), tr("Upload"), speed(s.up)),
        Island::Ai => {
            let all: Vec<_> = on_bar(st).map(|(p,w)| {
                if st.cfg.ai.detail != Detail::Rings {return format!("{} {}: {}",p.name,super::widgets::window_name(&w),limit(&st.cfg.ai,w.used));}
                let vi=smooth_core::i18n::language_code()=="vi";
                let values=quota_pair(p,utc(st)).into_iter().enumerate().map(|(i,w)|{
                    let name=if i==1 {if vi {"Tuần"}else{"Week"}} else if w.as_ref().is_some_and(|x|x.length!=86400) {if vi{"Phiên"}else{"Session"}} else if vi{"Ngày"}else{"Day"};
                    format!("{} {}",name,w.map_or_else(||"—".into(),|x|percent(1.-x.used/100.)))
                }).collect::<Vec<_>>().join(" · ");
                format!("{} · {} {}",p.name,if vi{"Còn lại"}else{"Remaining"},values)
            }).collect();
            all.join(", ")
        }
        Island::ScreenTime => span(st.screen.total(Date::of(st.now))),
        _ => String::new(),
    }
}

/// Islands that are one big button: what they are called and what they open.
fn whole(st: &State, i: Island) -> Option<(String, Act)> {
    let w = |s: &'static str| Some((tr(s).to_string(), Act::Toggle(What::Widget(i))));
    match i {
        Island::Pill => Some(match st.pill() {
            Pill::Toast => {
                let t = st.toast.as_ref()?;
                (
                    format!("{}: {}. {}", t.note.whole_sender(), t.note.title, t.note.body),
                    match &t.to {
                        To::Sender => Act::NoteOpen(t.note.id),
                        To::Thread(id) => Act::Agent(id.clone()),
                        To::Update => Act::Open(What::Update),
                    },
                )
            }
            Pill::Agents => match st.busy_agents()[..] {
                [a] => (format!("{}: {}", a.title, doing(a.phase)), Act::Agent(a.id.clone())),
                _ => ("T3 Code".into(), st.t3().map_or(Act::Toggle(What::Home), |a| Act::App(a.id.clone()))),
            },
            Pill::Shot => (tr("Screenshot").into(), Act::Open(What::Shot)),
            Pill::Code => (format!("{}: {}", tr("Copy"), st.code.as_ref()?.digits), Act::CopyCode),
            Pill::Media => (st.track.as_ref().map(|t| format!("{} – {}", t.title, t.artist))?, pill_action(st)),
            _ => (tr("Home").to_string(), pill_action(st)),
        }),
        Island::Memory => w("Memory"),
        Island::Cpu => w("Processor"),
        Island::Disk => w("Disks"),
        Island::Network => w("Network"),
        Island::Ai => w("AI limits"),
        Island::Github => w("GitHub"),
        Island::ScreenTime => w("Screen time"),
        Island::Wallpaper => w("Wallpaper"),
        Island::ShowDesktop => Some((super::settings::island_name(i).into(), Act::ShowDesktop)),
        Island::Status | Island::Apps | Island::Tray | Island::Pet => None,
    }
}

/// The AI accounts on the bar, each with the limit that stands for it.
fn on_bar(st: &State) -> impl Iterator<Item = (&smooth_core::usage::Plan, smooth_core::usage::Window)> {
    let seats = smooth_core::usage::seats(&st.cfg.ai, &st.accounts);
    st.accounts.iter().zip(seats).filter(|x| x.1 == smooth_core::config::Seat::Bar).filter_map(|(p, _)| Some((p, p.main(st.cfg.ai.number, utc(st))?)))
}

fn quota_pair(p:&smooth_core::usage::Plan,now:i64)->[Option<smooth_core::usage::Window>;2] {
    let best=|seconds|p.windows.iter().filter(|w|w.length==seconds).min_by_key(|w|!w.label.is_empty());
    let short=best(86400).or_else(||p.windows.iter().filter(|w|w.length>0 && w.length<86400).max_by_key(|w|(w.label.is_empty(),w.length)));
    [short,best(604800)].map(|w|w.map(|x|x.current(now)))
}
#[test]
fn quota_periods_and_reset(){
    use smooth_core::usage::{Plan,Window};
    let window=|length,used,resets_at|Window{length,used,resets_at,label:String::new()};
    let mut p=Plan{windows:vec![window(604800,50.,900),window(18000,30.,900)],..Default::default()};
    assert_eq!(quota_pair(&p,10)[0].as_ref().unwrap().length,18000);
    p.windows.push(window(86400,90.,20));
    let [day,week]=quota_pair(&p,30);
    assert_eq!(day.unwrap().used,0.);
    assert_eq!(week.unwrap().used,50.);
    assert_eq!(quota_color(1.).hex(),Color::WHITE.hex());
    assert!(quota_color(0.1).g<quota_color(0.5).g);
}
fn quota_color(left:f32)->Color {
    use smooth_core::color::rgb;
    let gold=rgb(0xffcf45);
    if left>=0.5 {gold.mix(Color::WHITE,(left-0.5)*2.)}
    else {rgb(0xff414d).mix(gold,((left-0.12)/0.38).clamp(0.,1.))}
}
pub fn percent(v: f32) -> String {
    smooth_core::i18n::percent((v.clamp(0.0, 1.0) * 100.0).round() as u32)
}
pub fn load_color(c: &Palette, v: f32) -> Color {
    if v > 0.92 {
        c.bad
    } else if v > 0.8 {
        c.warn
    } else {
        c.accent
    }
}
/// The empty part next to it. That is all there is to see of a limit with nothing left, so it has to say so.
pub fn load_track(c: &Palette, v: f32) -> Color {
    if v > 0.8 {
        load_color(c, v).alpha(0.3)
    } else {
        c.track
    }
}
/// How far a limit is used, in words.
pub fn limit(ai: &Ai, used: f32) -> String {
    let words = if ai.count == Count::Left { tr("{} left") } else { tr("{} used") };
    words.replace("{}", &percent(ai.shown(used / 100.0)))
}
pub fn speed(v: f64) -> String {
    format!("{}{}", bytes(v as u64), tr("/s"))
}

fn gauge(f: &mut Flow, v: f32, glyph: char) {
    let c = f.c;
    f.add(24.0, |ui, r| {
        ui.p.ring(r.cx(), r.cy(), 11.0, 2.4, v, load_color(&c, v), c.track);
        ui.p.icon(glyph, r, 10.0, c.dim);
    });
}

pub fn sky_glyph(s: Sky, day: bool) -> &'static str {
    match s {
        Sky::Clear if day => "☀️",
        Sky::Clear => "🌙",
        Sky::Partly if day => "⛅",
        Sky::Partly | Sky::Cloudy => "☁️",
        Sky::Fog => "🌫️",
        Sky::Rain => "🌧️",
        Sky::Snow => "🌨️",
        Sky::Storm => "⛈️",
    }
}
pub fn degrees(st: &State, t: f32) -> String {
    let t = if st.cfg.weather.units == smooth_core::config::Units::Fahrenheit { t * 1.8 + 32.0 } else { t };
    format!("{}°", t.round() as i32)
}
pub fn net_glyph(st: &State) -> char {
    let n = &st.net;
    if n.name.is_empty() {
        g::OFFLINE
    } else if n.wireless {
        g::WIFI[n.bars.min(4) as usize]
    } else {
        g::ETHERNET
    }
}
pub fn volume_glyph(st: &State) -> char {
    let s = &st.sound;
    match (s.volume * 100.0) as u32 {
        _ if s.muted => g::MUTE,
        0 => g::VOLUME[0],
        1..=33 => g::VOLUME[1],
        34..=66 => g::VOLUME[2],
        _ => g::VOLUME[3],
    }
}
pub fn battery_glyph(b: &smooth_platform::power::Battery) -> char {
    let i = (b.percent as usize + 5) / 10;
    if b.plugged {
        g::CHARGING[i.min(10)]
    } else if b.saver {
        g::SAVER[i.min(10)]
    } else {
        g::BATTERY[i.min(10)]
    }
}

/// What stands out about a battery. `rest` is for one that is simply there.
pub fn battery_color(b: &smooth_platform::power::Battery, c: &Palette, rest: Color) -> Color {
    if b.percent <= 10 && !b.plugged {
        c.bad
    } else if b.saver {
        c.warn
    } else if b.charging {
        c.good
    } else {
        rest
    }
}

pub fn device_glyph(k: DeviceKind) -> char {
    match k {
        DeviceKind::Other => g::BLUETOOTH,
        DeviceKind::Headphones => g::HEADPHONES,
        DeviceKind::Speaker => g::SPEAKER,
        DeviceKind::Keyboard => g::KEYBOARD,
        DeviceKind::Mouse => g::MOUSE,
        DeviceKind::Gamepad => g::GAMEPAD,
        DeviceKind::Phone => g::PHONE,
    }
}
/// The battery of a device is nobody's business until it runs out.
pub fn device_color(percent: u8, c: &Palette) -> Color {
    match percent {
        0..=10 => c.bad,
        11..=Status::LOW => c.warn,
        _ => c.dim,
    }
}

/// The symbols that open the quick settings, from left to right.
fn symbols(st: &State) -> Vec<Symbol> {
    let all = [
        (Symbol::Microphone, !st.in_use.microphone.is_empty()),
        (Symbol::Camera, !st.in_use.camera.is_empty()),
        (Symbol::Network, true),
        (Symbol::Sound, true),
        (Symbol::Battery, st.battery.is_some()),
    ];
    all.into_iter().filter(|(s, there)| *there && st.cfg.status.shows(*s)).map(|(s, _)| s).collect()
}
/// Is there always one of them to click on? What is only in use now and then does not count.
pub fn opens_quick(st: &State) -> bool {
    symbols(st).iter().any(|s| !matches!(s, Symbol::Microphone | Symbol::Camera))
}
/// What they say, in words.
pub fn status(st: &State) -> Vec<String> {
    let words = |s: &Symbol| match s {
        Symbol::Microphone => Some(tr("{} is listening").replace("{}", &st.app_name(st.in_use.microphone.first()?))),
        Symbol::Camera => Some(format!("{}: {}", tr("Camera in use"), st.app_name(st.in_use.camera.first()?))),
        Symbol::Network if st.net.flight => Some([tr("Airplane mode"), &st.net.name].join(" ").trim_end().to_string()),
        Symbol::Network if st.net.name.is_empty() => Some(tr("Not connected").to_string()),
        Symbol::Network => Some(st.net.name.clone()),
        Symbol::Sound if st.sound.muted => Some(tr("Muted").to_string()),
        Symbol::Sound => Some(format!("{} {}", tr("Volume"), percent(st.sound.volume))),
        Symbol::Battery => st.battery.as_ref().map(|b| format!("{}, {}", smooth_core::i18n::percent(b.percent), super::quick::battery(b))),
        _ => None,
    };
    symbols(st).iter().filter_map(words).collect()
}

fn pinned_tray(st: &State) -> impl Iterator<Item = usize> + '_ {
    st.cfg.bar.tray_pins.iter().flat_map(|key| st.tray.iter().enumerate().filter(move |(_, t)| t.available() && t.pin_key == *key).map(|(i, _)| i))
}

fn tray(f: &mut Flow, st: &State, ctx: Ctx) {
    let pins: Vec<_> = pinned_tray(st).collect();
    if pins.is_empty() {
        return;
    }
    let slots = ((ctx.w * 0.18 / 32.0) as usize).max(2);
    let visible = if pins.len() > slots { slots - 1 } else { pins.len() };
    f.gap(5.0);
    for &i in &pins[..visible] {
        f.add(32.0, |ui, r| super::quick::tray_icon(ui, i, r.center(32.0, 32.0)));
    }
    if visible < pins.len() {
        f.add(36.0, |ui, r| {
            let q = r.center(36.0, 32.0);
            ui.center(&format!("+{}", pins.len() - visible), q, 12.0, 600, ui.c.dim);
            ui.spot(q, tr("In the background"), 11.0, Act::Open(What::Quick(Quick::Main)));
        });
    }
    f.gap(5.0);
}

fn island(f: &mut Flow, st: &State, ctx: Ctx, i: Island) {
    let c = f.c;
    let day = Date::of(st.now);
    match i {
        Island::Pill => return pill(f, st),
        Island::Apps => return apps(f, st, ctx),
        Island::Tray => return tray(f, st, ctx),
        Island::ShowDesktop => return f.add(H, |ui, r| ui.p.icon(g::SCREEN, r, 18.0, c.text)),
        Island::Pet => {
            return f.add(st.cfg.studio.width(), |ui, r| {
                st.pet.draw(ui.p, r, c.text, &st.cfg.studio, ui.frame_clip);
                let s = ui.spot(r, tr("Pet"), 16.0, Act::Pet);
                s.alt = Act::PetStatus;
            })
        }
        Island::Status => {
            f.gap(6.0);
            let chunk = |f: &mut Flow, label: &str, detail: String, tip: Option<String>, act: Act, draw: &mut dyn FnMut(&mut Flow)| {
                let from = f.x;
                // The clickable area goes under what is drawn, so reserve it first.
                f.gap(9.0);
                draw(f);
                f.gap(9.0);
                let r = rect(from, 4.0, f.x - from, f.h - 8.0);
                if let Some(ui) = &mut f.ui {
                    let s = ui.spot(r, label, 16.0, act);
                    s.alt = Act::Open(What::Menu(Menu::Bar));
                    s.detail = detail;
                    s.tip = tip;
                }
            };
            if let Some(w) = st.weather.as_ref().filter(|_| st.cfg.status.shows(Symbol::Weather)) {
                chunk(f, tr("Weather"), degrees(st, w.temp), None, Act::Toggle(What::Weather), &mut |f| {
                    f.text(sky_glyph(w.sky, w.day), 14.0, 400, c.text);
                    f.gap(5.0);
                    f.text(&degrees(st, w.temp), 13.0, 600, c.text);
                });
            }
            if let Some(l) = st.keyboard.layout() {
                chunk(f, tr("Keyboard language"), l.name.clone(), Some(l.name.clone()), Act::Open(What::Menu(Menu::Keyboard)), &mut |f| {
                    // As wide as the widest of them, so that the clock stays where it is.
                    let widest = st.keyboard.layouts.iter().map(|l| l.short.as_str()).max_by(|a, b| f.wide(a, 12.5, 600).total_cmp(&f.wide(b, 12.5, 600)));
                    f.sized(st.keyboard.sign.unwrap_or(&l.short), widest.unwrap_or(""), 12.5, 600, c.dim);
                });
            }
            let rings = if st.cfg.status.devices { rings(&st.net.devices) } else { vec![] };
            if !rings.is_empty() {
                let words: Vec<_> = rings.iter().map(|(d, v)| format!("{} {}", d.name, smooth_core::i18n::percent(*v))).collect();
                chunk(f, "Bluetooth", words.join(", "), Some(words.join(" · ")), Act::Toggle(What::Quick(Quick::Bluetooth)), &mut |f| {
                    for (n, (d, v)) in rings.iter().enumerate() {
                        f.gap(if n > 0 { 7.0 } else { 0.0 });
                        f.add(20.0, |ui, r| {
                            let col = device_color(*v, &c);
                            ui.p.ring(r.cx(), r.cy(), 9.0, 2.0, *v as f32 / 100.0, col, c.track);
                            ui.p.icon(device_glyph(d.kind), r, 9.0, col);
                        });
                    }
                });
            }
            let shown = symbols(st);
            if !shown.is_empty() {
                let words = status(st);
                chunk(f, tr("Quick settings"), words.join(", "), Some(words.join(" · ")), Act::Toggle(What::Quick(Quick::Main)), &mut |f| {
                    for (n, s) in shown.iter().enumerate() {
                        if n > 0 {
                            f.gap(if matches!(shown[n - 1], Symbol::Microphone | Symbol::Camera) { 7.0 } else { 8.0 });
                        }
                        match (s, &st.battery) {
                            (Symbol::Microphone, _) => f.icon(g::MIC, 13.0, c.warn),
                            (Symbol::Camera, _) => f.icon(g::CAMERA, 13.0, c.good),
                            // Wi-Fi can stay on in airplane mode, and then nothing else would tell.
                            (Symbol::Network, _) if st.net.flight => f.icon(g::AIRPLANE, 15.0, c.text),
                            (Symbol::Network, _) => f.icon(net_glyph(st), 15.0, if st.net.online { c.text } else { c.dim }),
                            (Symbol::Sound, _) => f.icon(volume_glyph(st), 15.0, if st.sound.muted { c.dim } else { c.text }),
                            (Symbol::Battery, Some(b)) => {

                                let low = b.percent <= Status::LOW && !b.plugged;
                                let number = match st.cfg.status.battery_percent {
                                    Percentage::Always => true,
                                    Percentage::Low => low,
                                    Percentage::Never => false,
                                };
                                if number {
                                    f.add(41., |ui,r| {
                                        use smooth_core::color::rgb;
                                        let body=rect(r.x+1.,r.cy()-8.,36.,16.);
                                        let capacity=b.percent.min(100);
                                        let color=match capacity {0..=20=>rgb(0xff737e),21..=59=>rgb(0xffcb55),_=>rgb(0x72dc9a)};
                                        ui.p.fill(body,4.,rgb(0x222833));
                                        let inner=body.inset(1.5,1.5);
                                        if capacity>0 {ui.p.fill(rect(inner.x,inner.y,inner.w*capacity as f32/100.,inner.h),2.,color);}
                                        ui.p.stroke(body,4.,1.,color);
                                        ui.p.fill(rect(body.right()+1.,body.cy()-3.,2.5,6.),1.,color);
                                        let text = smooth_core::i18n::percent(capacity);
                                        let mut empty = body;
                                        let filled = empty.cut_left(1.5 + inner.w * capacity as f32 / 100.);
                                        for (clip, ink) in [(filled, rgb(0x111823)), (empty, Color::WHITE)] {
                                            if clip.w > 0. {
                                                ui.p.clip(clip);
                                                ui.center(&text, body, 10.5, 700, ink);
                                                ui.p.unclip();
                                            }
                                        }
                                    });
                                } else {
                                    f.icon(battery_glyph(b),17.,battery_color(b,&c,c.text));
                                }
                            }
                            _ => {}
                        }
                    }
                });
            }
            let date = st.bar_date(st.cfg.status.date);
            // With everything hidden there would be no island left to click on.
            let clock = st.cfg.status.shows(Symbol::Clock) || date.is_empty() && f.x == 6.0;
            if !clock && date.is_empty() {
                f.gap(6.0);
                return;
            }
            let long = smooth_core::i18n::long_date(day);
            chunk(f, tr("Home"), format!("{long}, {}", st.clock(minutes(st.now))), Some(smooth_core::i18n::capital(&long)), Act::Toggle(What::Home), &mut |f| {
                let (time, like) = (st.bar_clock(st.now), st.bar_clock(20 * 3600));
                if !clock {
                    return f.text(&date, 13.0, 400, c.dim);
                }
                if st.cfg.status.two_lines && !date.is_empty() {
                    let w = f.wide(&date, 11.0, 400).max(f.wide(&time, 12.5, 600)).max(f.wide(&like, 12.5, 600)).ceil() + 1.0;
                    return f.add(w, |ui, r| {
                        ui.center(&time, rect(r.x, r.cy() - 16.0, r.w, 17.0), 12.5, 600, c.text);
                        ui.center(&date, rect(r.x, r.cy() + 1.0, r.w, 14.0), 11.0, 400, c.dim);
                    });
                }
                if !date.is_empty() {
                    f.text(&date, 13.0, 400, c.dim);
                    f.gap(7.0);
                }
                f.sized(&time, &like, 13.5, 600, c.text);
            });
            f.gap(6.0);
            return;
        }
        _ => {}
    }
    f.gap(10.0);
    match i {
        Island::Memory => {
            let s = &st.stats;
            let v = if s.mem_total > 0 { s.mem_used as f32 / s.mem_total as f32 } else { 0.0 };
            gauge(f, v, g::MEMORY);
            f.gap(8.0);
            f.sized(&percent(v), &percent(1.0), 13.0, 600, c.text);
            f.gap(6.0);
            // As wide as with a digit after the point, which is not always there.
            const GB: u64 = 1 << 30;
            f.sized(&bytes(s.mem_used), &bytes(s.mem_total / GB * GB + GB * 4 / 5), 12.5, 400, c.dim);
        }
        Island::Cpu => {
            let v = st.stats.cpu;
            f.icon(g::CPU, 15.0, c.dim);
            f.gap(7.0);
            f.sized(&percent(v), &percent(1.0), 13.0, 600, c.text);
            f.gap(8.0);
            f.add(52.0, |ui, r| {
                let mut h: Vec<f32> = st.cpu.iter().copied().collect();
                while h.len() < 30 {
                    h.insert(0, 0.0);
                }
                ui.p.chart(rect(r.x, 11.0, r.w, r.h - 22.0), &h[h.len() - 30..], 1.6, load_color(&c, v), true);
            });
        }
        Island::Disk => {
            let d = st.stats.disks.first().cloned().unwrap_or_default();
            match st.cfg.bar.disk {
                DiskShows::Free => {
                    let v = if d.total > 0 { 1.0 - d.free as f32 / d.total as f32 } else { 0.0 };
                    gauge(f, v, g::DISK);
                    f.gap(8.0);
                    f.text(&bytes(d.free), 13.0, 600, c.text);
                    f.gap(5.0);
                    f.text(tr("free"), 12.5, 400, c.dim);
                }
                DiskShows::Activity => {
                    gauge(f, d.busy, g::DISK);
                    f.gap(8.0);
                    f.sized(&percent(d.busy), &percent(1.0), 13.0, 600, c.text);
                }
            }
        }
        Island::Network => {
            for (glyph, v) in [('↓', st.stats.down), ('↑', st.stats.up)] {
                f.text(&glyph.to_string(), 13.0, 600, c.accent);
                f.gap(4.0);
                f.sized(&speed(v), "88.8 MB/s", 12.5, 400, c.text);
                f.gap(if glyph == '↓' { 8.0 } else { 0.0 });
            }
        }
        Island::Ai => {
            let mut any = false;
            let cfg = &st.cfg.ai;
            if cfg.detail == Detail::Rings && on_bar(st).next().is_some() {
                f.x=6.;
                for (p,_) in on_bar(st) {
                    f.add(30.,|ui,r|{
                        for (i,w) in quota_pair(p,utc(st)).into_iter().enumerate(){
                            let radius=if i==0{11.5}else{7.25};
                            let left=w.as_ref().map_or(0.,|v|(1.-v.used/100.).clamp(0.,1.));
                            let ink=quota_color(left);
                            let track=if w.is_none(){c.dim.alpha(0.22)}else if left==0.{ink.alpha(0.55)}else{c.dim.alpha(0.35)};
                            ui.p.ring(r.cx(),r.cy(),radius,2.45,left,ink,track);
                        }
                    });
                }
                f.gap(6.);
                return;
            }
            for (p, w) in on_bar(st) {
                let v = w.used / 100.0;
                let shown = cfg.shown(v);
                f.gap(if any { 12.0 } else { 0.0 });
                any = true;
                f.add(20.0, |ui, r| ui.p.ring(r.cx(), r.cy(), 8.5, 3.0, shown, load_color(&c, v), load_track(&c, v)));
                f.gap(7.0);
                if cfg.detail == Detail::Names {
                    f.text(&p.name, 12.5, 400, c.dim);
                    f.gap(5.0);
                }
                f.sized(&percent(shown), &percent(1.0), 13.0, 600, c.text);
            }
            if !any {
                f.icon(g::BOLT, 14.0, c.dim);
                f.gap(7.0);
                f.text(tr("AI limits"), 12.5, 400, c.dim);
            }
        }
        Island::Github => {
            let today = st.github.iter().find(|d| d.0 == day).map_or(0, |d| d.2);
            f.icon(g::CODE, 14.0, c.dim);
            f.gap(8.0);
            f.text(&today.to_string(), 13.0, 600, c.text);
            f.gap(5.0);
            f.text(tr("today"), 12.5, 400, c.dim);
            f.gap(9.0);
            for i in (0..7).rev() {
                let level = st.github.iter().find(|d| d.0 == day.add(-i)).map_or(0, |d| d.1);
                f.add(10.0, |ui, r| ui.p.fill(r.center(10.0, 10.0), 3.0, level_color(&c, level)));
                f.gap(if i > 0 { 3.0 } else { 0.0 });
            }
        }
        Island::ScreenTime => {
            for (id, _) in st.screen.top(day, 3) {
                f.add(20.0, |ui, r| ui.picture(&IconRef::App(id), r.center(20.0, 20.0)));
                f.gap(3.0);
            }
            f.gap(5.0);
            f.text(&span(st.screen.total(day)), 13.0, 600, c.text);
        }
        Island::Wallpaper => {
            f.x = 5.0;
            f.add(74.0, |ui, r| {
                let r = r.inset(0.0, 5.0);
                match st.desktops.get(&ctx.monitor) {
                    Some(b) => ui.p.image(b, r, r.h / 2.0, 1.0),
                    None => ui.p.fill(r, r.h / 2.0, c.track),
                }
            });
            f.gap(5.0);
            return;
        }
        _ => {}
    }
    // Match the leading padding on the three status meters so an expanded
    // status panel is less likely to displace a centered island.
    f.gap(if matches!(i,Island::Memory|Island::Cpu|Island::Disk){10.}else{14.});
}

/// Seconds since 1970 in UTC; the state keeps local time.
pub fn utc(_: &State) -> i64 {
    smooth_platform::util::now()
}
pub fn level_color(c: &Palette, level: u8) -> Color {
    match level {
        0 => c.track,
        n => c.accent.alpha([0.35, 0.55, 0.78, 1.0][(n as usize - 1).min(3)]),
    }
}

/// Where the icon of an app goes, and the top of its dot. Icons grow away from the edge of the screen, so the dot is on
/// the side of the edge.
fn places(r: Rect, icon: f32, edge: Edge) -> (Rect, f32) {
    let (up, dot) = if edge == Edge::Top { (-1.0, r.y + 2.6) } else { (1.0, r.bottom() - 6.0) };
    (rect(r.cx() - icon / 2.0, r.cy() - icon / 2.0 - up, icon, icon), dot)
}

fn apps(f: &mut Flow, st: &State, ctx: Ctx) {
    let c = f.c;
    let icon = st.cfg.bar.icon_size;
    f.gap(5.0);
    f.add(SLOT, |ui, r| {
        let a = r.center(36.0, 32.0);
        ui.out.sprites.push(Sprite { key: START.into(), r: a.center(icon, icon), draw: Drawn::Mark, magnify: true });
        let s = ui.spot(a, tr("Start"), 11.0, Act::Toggle(What::Start));
        s.alt = Act::Open(What::Menu(Menu::Power));
        s.pic = Some(START.into());
    });
    let tasks = st.tasks_on(ctx.monitor);
    let n = tasks.len().min(ctx.apps);
    for t in &tasks[..n] {
        f.add(SLOT, |ui, r| {
            let name = st.app_name(&t.id);
            let on = t.windows.contains(&st.active);
            let alert = st.alert(t);
            let open = if t.windows.is_empty() { String::new() } else { format!(", {}", plural(t.windows.len() as u64, "window", "windows")) };
            let s = ui.spot(r.center(38.0, 34.0), &format!("{name}{open}"), 11.0, Act::App(t.id.clone()));
            s.alt = Act::Open(What::Menu(Menu::App(t.id.clone())));
            s.tip = st.cfg.bar.labels.then(|| name.clone());
            s.drag = Some(t.id.clone());
            s.pic = s.drag.clone();
            let (mut icon, dot) = places(r, icon, st.cfg.bar.edge);
            if let Some(start) = st.wind {
                let phase = start.elapsed().as_secs_f32() / 0.68 - r.cx() / ui.p.area().w * 0.62;
                if (0.0..0.38).contains(&phase) {
                    let a = (phase * 8.26).sin();
                    icon = icon.offset(a * (4.0 + (phase * 49.).sin() * 3.), -a * 4.);
                }
            }
            let draw = match st.app_icon(&t.id) {
                Some(b) => Drawn::Icon(b, 1.0),
                None => Drawn::Letter(name),
            };
            ui.out.sprites.push(Sprite { key: t.id.clone(), r: icon, draw, magnify: true });
            if !t.windows.is_empty() {
                let w = if on {
                    16.0
                } else if t.windows.len() > 1 {
                    9.0
                } else {
                    4.0
                };
                let col = if alert {
                    c.warn
                } else if on {
                    c.accent
                } else {
                    c.faint
                };
                ui.out.sprites.push(Sprite { key: format!("dot:{}", t.id), r: rect(r.cx() - w / 2.0, dot, w, 3.4), draw: Drawn::Dot(col), magnify: false });
            }
        });
    }
    if n < tasks.len() {
        f.add(SLOT, |ui, r| {
            let alert = tasks[n..].iter().any(|t| st.alert(t));
            ui.p.icon(g::MORE, r, 16.0, if alert { c.warn } else { c.dim });
            ui.spot(r.center(36.0, 32.0), tr("More apps"), 11.0, Act::Toggle(What::Widget(Island::Apps)));
        });
    }
    f.add(36., |ui, r| {
        let t = st.gear_light;
        let b = r.center(29. + 4. * t, 29. + 4. * t).offset(0., -1.5 * t);
        ui.p.circle(b.cx(), b.cy(), 18., c.accent.alpha(0.24 * t));
        let parked = st.parked.is_some();
        ui.p.fill(b, b.w / 2., c.accent.alpha(if parked { 0.32 + 0.4 * t } else { 0.13 + 0.55 * t }));
        ui.p.stroke(b, b.w / 2., 0.85 + 0.55 * t, c.accent.mix(Color::WHITE, t * 0.65).alpha(0.37 + t * 0.6));
        if parked {
            ui.p.fill(rect(b.cx() - 6., b.bottom() - 1., 12., 2.5), 1.25, c.accent);
        }
        let label = if parked { "Restore Smooth settings" } else { "Smooth settings" };
        ui.p.icon(g::SETTINGS, b, 16. + 3. * t, c.dim.mix(Color::WHITE, t));
        let s = ui.spot(r.center(34., 35.), label, 16., Act::Gear);
        s.tip = Some(label.into());
        s.alt = Act::Open(What::Settings(Page::Pet));
    });
    if st.cfg.studio.get("sweep", 1) != 0 {
        f.add(36., |ui, r| {
            let t = st.sweep_light;
            let d = 27. + 3. * t;
            let b = r.center(d, d);
            let rose = smooth_core::color::rgb(0xff526c);
            let coral = smooth_core::color::rgb(0xff906a);
            ui.p.circle(r.cx(), r.cy(), 17.5, rose.alpha(0.23 * t));
            ui.p.fill_gradient(b, d / 2., &[(0., coral.alpha(0.22 + 0.78 * t)), (1., rose.alpha(0.17 + 0.83 * t))], true);
            ui.p.stroke(b, d / 2., 0.9, rose.mix(Color::WHITE, 0.42).alpha(0.36 + 0.42 * t));
            ui.p.icon(g::CLOSE, b, 12. + 2. * t, c.bad.mix(Color::WHITE, t));
            let s = ui.spot(b, "Close all apps", 14., Act::Sweep);
            s.tip = Some("Close all apps".into());
            s.alt = Act::Open(What::Menu(Menu::Running(0)));
        });
    }
    if let (Some(ui), Some(t)) = (&mut f.ui, st.wind) {
        let x = t.elapsed().as_secs_f32() / 0.68 * (f.x + 120.);
        for (j, w) in [48., 90., 72., 38.].into_iter().enumerate() {
            ui.p.fill_gradient(rect(x - w - j as f32 * 7., 9. + j as f32 * 7., w, 2.), 1., &[(0., c.text.alpha(0.)), (1., c.text.alpha(0.86))], true);
        }
    }
    f.gap(5.0);
}

pub(super) fn finish(ui: &Ui, area: Rect) {
    let st = ui.st;
    let mode = st.cfg.studio.get("finish", 0);
    let shine = st.cfg.studio.get("shine", 65).clamp(0, 100) as f32 / 100.;
    if mode == 4 {
        let a = area.inset(1., 1.);
        let hue = smooth_core::color::rgb;
        ui.p.fill_gradient(
            a,
            a.h / 2.,
            &[(0., hue(0x54ebdd).alpha(0.34 * shine)), (0.36, hue(0x6180ff).alpha(0.11 * shine)), (0.74, hue(0xa56dff).alpha(0.45 * shine)), (1., hue(0xff9bb8).alpha(0.34 * shine))],
            true,
        );
    }
    if mode != 3 {
        let a = area.inset(0.6, 0.6);
        let k = shine * if mode == 0 { 0.25 } else { 1. };
        ui.p.fill_gradient(a, a.h / 2., &[(0., Color::WHITE.alpha(0.28 * k)), (0.28, Color::WHITE.alpha(0.015 * k)), (0.78, Color::BLACK.alpha(0.06 * k)), (1., Color::WHITE.alpha(0.14 * k))], false);
        ui.p.stroke(a, a.h / 2., 0.9, Color::WHITE.alpha(0.33 * k));
    }
    if mode == 2 || mode == 4 {
        let a = area.inset(1., 1.);
        let white = Color::WHITE;
        ui.p.fill_gradient(
            a,
            a.h / 2.,
            &[(0., white.alpha(0.28 * shine)), (0.11, white.alpha(0.07 * shine)), (0.42, white.alpha(0.01 * shine)), (0.72, Color::BLACK.alpha(0.055 * shine)), (1., white.alpha(0.18 * shine))],
            false,
        );
        ui.p.fill_gradient(a, a.h / 2., &[(0., white.alpha(0.24 * shine)), (0.08, white.alpha(0. * shine)), (0.88, white.alpha(0. * shine)), (1., white.alpha(0.16 * shine))], true);
        ui.p.stroke(a.inset(1., 1.), a.h / 2., 0.8, white.alpha(0.24 * shine));
    }
}

/// What an agent is up to.
pub fn doing(p: Phase) -> &'static str {
    match p {
        Phase::Question => tr("Waiting for your answer"),
        Phase::Approval => tr("Waiting for your permission"),
        Phase::Failed => tr("Stopped by an error"),
        Phase::Done => tr("Finished"),
        Phase::Working | Phase::Idle => tr("At work"),
    }
}
pub fn greeting(st: &State) -> String {
    let hello = match minutes(st.now) / 60 {
        5..=11 => tr("Good morning"),
        12..=17 => tr("Good afternoon"),
        18..=22 => tr("Good evening"),
        _ => tr("Good night"),
    };
    let name = if st.cfg.general.name.is_empty() { st.user.split(' ').next().unwrap_or("") } else { &st.cfg.general.name };
    let s = &st.cfg.studio;
    if s.get("pill", 0) == 2 {
        return format!("{} · {}", st.wins.len(), st.wins.iter().find(|w| w.hwnd == st.active).or(st.wins.first()).map_or_else(|| "Windows".to_string(), |w| super::hub::title(st, w)));
    }
    if s.get("pill", 0) == 0 && s.get("active_app", 0) != 0 {
        if let Some(w) = st.wins.iter().find(|w| w.hwnd == st.active) {
            return super::hub::title(st, w);
        }
    }
    let key = match minutes(st.now) / 60 {
        5..=11 => "morning",
        12..=17 => "day",
        18..=22 => "evening",
        _ => "night",
    };
    let k = if st.sound.muted && !s.line("silent").is_empty() {
        "silent"
    } else if st.wins.len() >= 5 && !s.line("busy").is_empty() {
        "busy"
    } else {
        key
    };
    if !s.line(k).is_empty() {
        return expand(st, s.line(k), name);
    }
    if name.is_empty() {
        hello.into()
    } else {
        format!("{hello}, {name}")
    }
}
/// The colour of the album cover, if that is wanted and there is one.
pub fn music_color(st: &State) -> Color {
    st.cover.as_ref().and_then(|c| c.2).filter(|_| st.cfg.look.album_colour).unwrap_or(st.pal.accent)
}

/// Where the picture of a screenshot sits in the pill.
pub fn shot_place(st: &State) -> Option<Rect> {
    let p = st.stash.get(st.shot?.id)?.picture?;
    let w = (SHOT_H * p.w as f32 / p.h.max(1) as f32).clamp(SHOT_H, 64.0).round();
    Some(rect(star_width(st) + SHOT_GAP, (PILL_H - SHOT_H) / 2.0, w, SHOT_H))
}

fn expand(st: &State, template: &str, name: &str) -> String {
    let m = minutes(st.now);
    template
        .replace("{name}", name)
        .replace("{time}", &format!("{:02}:{:02}", m / 60, m % 60))
        .replace("{apps}", &st.wins.len().to_string())
        .replace("{volume}", &percent(st.sound.volume))
        .replace("{title}", st.track.as_ref().map_or("", |t| t.title.as_str()))
        .replace("{artist}", st.track.as_ref().map_or("", |t| t.artist.as_str()))
        .chars()
        .take(180)
        .collect()
}
fn pill_action(st: &State) -> Act {
    Act::Toggle(match st.cfg.studio.get("action", 4) {
        4 => What::Widget(Island::Pill),
        1 => return Act::Open(What::Menu(Menu::Running(0))),
        2 => What::Quick(Quick::Main),
        3 => What::Start,
        _ => What::Home,
    })
}
// Always reserve a single slot. Changes in progress or battery state never
// shift the playback buttons while a pointer is over them.
fn star_width(st: &State) -> f32 {
    if st.cfg.studio.get("secondary", 1) != 0 && st.cfg.studio.get("controls", 1) != 0 { 43. } else { 0. }
}
fn side_action(f: &mut Flow, st: &State, mode: &Pill) {
    if star_width(st) == 0. {
        return;
    }
    f.add(star_width(st), |ui, r| {
        let c = ui.c;
        // A right press does what this slot used to do when something was going on.
        let alt = if st.timer.is_some() && mode != &Pill::Timer {
            Act::TimerPause
        } else if st.battery.is_some_and(|b| !b.plugged && b.percent <= 20) {
            Act::Open(What::Quick(Quick::Power))
        } else if !st.live.is_empty() {
            Act::Deck(4, 0)
        } else {
            Act::Deck(3, 0)
        };
        let cell = r.center(36., 36.).offset(3.5, 0.);
        let gold = smooth_core::color::rgb(0xffb433);
        if st.star_hot || st.star_open {
            ui.p.fill(cell, 18., gold.alpha(0.17));
        }
        // A four-pointed sparkle, drawn line by line.
        let sparkle = |x: f32, y: f32, size: f32| {
            let mut dy = -size;
            while dy < size {
                let half = (size.powf(0.6) - (dy + 0.25).abs().min(size).powf(0.6)).powf(1.0 / 0.6);
                ui.p.fill(rect(x - half, y + dy, half * 2.0, 0.6), 0.0, gold);
                dy += 0.5;
            }
        };
        // The small ones shrink and come back, each a little after the last.
        let wave = |late: f32| if st.star_hot { 1.0 - 0.65 * (st.star_t as f32 * 0.074 - late).sin().abs() } else { 1.0 };
        let k = 0.9 * if st.star_hot { 1.18 } else { 1.0 + 0.1 * st.star_turn };
        // Placed as in the demo's drawing, 32 across, and turned half way round when the panel is up.
        let (sin, cos) = (st.star_turn * std::f32::consts::PI).sin_cos();
        let (x, y) = (cell.cx(), cell.cy());
        for (px, py, size) in [(14.0, 19.0, 12.5), (25.0, 9.0, 6.0 * wave(0.0)), (6.0, 8.0, 4.0 * wave(0.56)), (27.0, 27.0, 3.0 * wave(1.0))] {
            let (dx, dy) = ((px - 16.0) * k, (py - 16.0) * k);
            sparkle(x + dx * cos - dy * sin, y + dx * sin + dy * cos, size * k);
        }
        if st.star_burst > 0 {
            let gone = f32::from(10 - st.star_burst.min(10)) / 10.0;
            let dot = 5.0 * (1.0 - gone);
            for i in 0..10 {
                let angle = i as f32 * 0.628;
                ui.p.fill(rect(x + angle.cos() * 30.0 * gone - dot / 2.0, y + angle.sin() * 30.0 * gone - dot / 2.0, dot, dot), dot / 2.0, smooth_core::color::rgb(0xffd27a));
            }
        }
        if st.cfg.home.notifications && !st.notes.is_empty() {
            ui.p.fill(rect(cell.x + 3.0, cell.y + cell.h - 7.0, 5.0, 5.0), 2.5, c.bad);
        }
        let label = if smooth_core::i18n::language_code() == "vi" { "Tác vụ đang chạy" } else { "Running tasks" };
        let s = ui.spot(cell, label, 14., Act::Deck(6, 0));
        s.tip = Some(label.into());
        s.alt = alt;
    });
}
fn controls(f: &mut Flow, st: &State) {
    if st.cfg.studio.get("controls", 1) == 0 {
        return;
    }
    use smooth_platform::media::Cmd;
    let mut key = |icon, label: &str, act| {
        let size = if st.track.is_none() { 25. } else { 28. };
        f.add(size, |ui, r| {
            ui.icon_button(r.center(size - 1., 28.), icon, label, act);
        })
    };
    if let Some(t) = &st.track {
        if t.can_prev {
            key(g::PREV, "Previous", Act::Media(Cmd::Prev));
        }
        key(if t.playing { g::PAUSE } else { g::PLAY }, "Play / pause", Act::Media(Cmd::Toggle));
        if t.can_next {
            key(g::NEXT, "Next", Act::Media(Cmd::Next));
        }
    }
    key(volume_glyph(st), "Mute · scroll for volume", Act::Mute);
}
fn pill(f: &mut Flow, st: &State) {
    let mode = st.pill();
    side_action(f, st, &mode);
    pill_content(f, st, mode);
    if st.cfg.studio.get("controls", 1) == 0 { return; }
    f.add(25., |ui, r| {
        let s = ui.icon_button(r.center(24., 28.), if st.cfg.bar.edge == Edge::Top { g::DOWN } else { g::UP }, "Pill Hub", Act::Toggle(What::Widget(Island::Pill)));
        s.tip = Some(crate::local::label("Hub · Right-click for tools").into());
        s.alt = Act::Deck(2, 0);
    });
    f.gap(5.);
}
fn pill_content(f: &mut Flow, st: &State, mode: Pill) {
    let c = f.c;
    match mode {
        Pill::Idle => {
            if star_width(st) == 0. { f.gap(7.); }
            let smart = st.cfg.studio.get("smart", 1) != 0;
            let alerts = st.cfg.home.notifications && !st.notes.is_empty();
            if let Some(job) = st.live.first().filter(|_| st.cfg.studio.get("live", 1) != 0 && st.cfg.studio.get("pill", 0) == 0) {
                let tag = job.progress.map_or(crate::local::label(&job.name).to_string(), |p| format!("{} {p}%", crate::local::label(&job.name)));
                f.add(25., |ui, r| {
                    ui.p.icon(g::SPEED, r, 16., c.accent);
                    ui.spot(r, "Live Activities", 12., Act::Deck(4, 0));
                });
                f.add(125., |ui, r| {
                    ui.text(&tag, r, 13., 600, c.text);
                    ui.spot(r, "Live Activities", 10., Act::Deck(4, 0));
                    if let Some(p) = job.progress {
                        ui.p.fill(rect(r.x, r.bottom() - 6., r.w * p as f32 / 100., 2.), 1., c.accent);
                    }
                });
                f.gap(4.);
                controls(f, st);
                f.gap(6.);
                return;
            }
            if smart && (alerts || st.cfg.home.todo && st.todos.iter().any(|t| !t.done)) {
                f.add(24., |ui, r| {
                    let (icon, label, action) = if alerts { (g::BELL, "Notifications", Act::Deck(3, 0)) } else { (g::TODO, "Tasks", Act::Tab(Tab::Todo)) };
                    ui.icon_button(r.center(24., 28.), icon, label, action).tip = Some(label.into());
                    ui.p.circle(r.right() - 3., r.cy() - 7., 2.5, c.accent);
                });
            } else if star_width(st) == 0. {
                f.add(15., |ui, r| {
                    let ink = c.accent.mix(c.text, 0.18);
                    ui.p.spark(r.cx() + 0.5, r.cy(), 6.4, ink);
                });
            }
            f.gap(4.0);
            let mut msg = greeting(st);
            if st.cfg.studio.get("count", 0) != 0 {
                msg = format!("{} · {msg}", st.wins.len());
            }
            f.add((f.wide(&msg, 13.5, 600) + 2.).min(200.), |ui, r| ui.text(&msg, r, 13.5, 600, c.text));
            f.gap(3.);
            controls(f, st);
            f.gap(5.);
        }
        Pill::Agents => {
            let list = st.busy_agents();
            let Some(a) = list.first() else { return };
            let waits = a.phase.waits();
            f.gap(11.0);
            f.add(26.0, |ui, r| match st.t3() {
                Some(a) => ui.picture(&IconRef::App(a.id.clone()), r.center(26.0, 26.0)),
                None => ui.p.icon(g::CODE, r, 16.0, c.dim),
            });
            f.gap(10.0);
            let n = list.len() as u64;
            let title = match n {
                1 => a.title.clone(),
                _ if waits => plural(n, "agent waits for you", "agents wait for you"),
                _ => plural(n, "agent at work", "agents at work"),
            };
            let w = f.sh.measure(&title, 13.0, 600, None).0.ceil() + 2.0;
            f.add(w.clamp(60.0, 230.0), |ui, r| {
                if n > 1 {
                    return ui.text(&title, r, 13.0, 600, if waits { c.warn } else { c.text });
                }
                ui.text(&title, rect(r.x, 6.0, r.w, 18.0), 13.0, 600, c.text);
                ui.text(doing(a.phase), rect(r.x, 23.0, r.w, 16.0), 11.5, 400, if waits { c.warn } else { c.dim });
            });
            f.gap(18.0);
        }
        Pill::Media => {
            let Some(t) = &st.track else { return };
            f.gap(8.0);
            f.add(30.0, |ui, r| {
                let r = r.center(30.0, 30.0);
                match &st.cover {
                    Some(k) => ui.p.image(&k.1, r, 9.0, 1.0),
                    None => ui.picture(&IconRef::App(t.app.clone()), r),
                }
                if let Some(act) = super::home::player_target(st, &t.app) {
                    ui.spot(r, "Open player", 9., act).tip = Some("Open player".into());
                }
            });
            f.gap(10.0);
            let name = if st.cfg.general.name.is_empty() { st.user.split(' ').next().unwrap_or("") } else { &st.cfg.general.name };
            let tpl = st.cfg.studio.line("music");
            let song = if tpl.is_empty() { t.title.clone() } else { expand(st, tpl, name) };
            let w = f.sh.measure(&song, 13.0, 600, None).0.max(f.sh.measure(&t.artist, 11.5, 400, None).0).ceil() + 2.0;
            let shown = w.clamp(60.0, 158.0);
            f.add(shown, |ui, r| {
                let full = ui.p.measure(&song, 13.0, 600);
                let (title, artist) = if t.artist.is_empty() { (r, None) } else { (rect(r.x, 6.0, r.w, 18.0), Some(rect(r.x, 23.0, r.w, 16.0))) };
                let style = Ui::style(13.0, 600, c.text, Align::Left);
                if full > r.w && st.cfg.look.marquee && st.look.animations {
                    ui.out.marquee = Some((title, song.clone(), style));
                } else {
                    ui.p.text(&song, title, style);
                }
                if let Some(a) = artist {
                    ui.text(&t.artist, a, 11.5, 400, c.dim);
                }
                if t.duration > 0. && st.cfg.studio.get("timeline", 1) != 0 {
                    let level = (t.now() / t.duration).clamp(0., 1.) as f32;
                    let line = rect(r.x, r.bottom() - 5., r.w, 2.);
                    ui.p.fill(line, 1., c.track);
                    ui.p.fill(rect(line.x, line.y, (line.w * level).max(2.), 2.), 1., music_color(st));
                    if t.can_seek {
                        let spot = ui.spot(rect(line.x, line.cy() - 4., line.w, 8.), "Seek", 2., Act::Slide(Slide::Seek));
                        spot.role = Role::Slider;
                        spot.value = level;
                        spot.glow = None;
                    }
                }
            });
            f.gap(14.0);
            f.add(26.0, |ui, r| ui.out.wave = Some((r.center(26.0, 20.0), music_color(st))));
            controls(f, st);
            f.gap(8.0);
        }
        Pill::Timer => {
            let Some(t) = &st.timer else { return };
            let left = t.left().as_secs_f32();
            f.gap(10.0);
            f.add(28.0, |ui, r| {
                ui.p.ring(r.cx(), r.cy(), 12.0, 3.0, left / t.total.max(1) as f32, c.accent, c.track);
                ui.p.icon(if t.focus { g::FOCUS } else { g::TIMER }, r, 11.0, c.dim);
            });
            f.gap(10.0);
            f.sized(&countdown(left.ceil() as i64), &countdown(t.total), 15.0, 600, c.text);
            f.gap(8.0);
            f.text(
                if t.paused.is_some() {
                    tr("Paused")
                } else if t.focus {
                    tr("Focus")
                } else {
                    tr("Timer")
                },
                12.5,
                400,
                c.dim,
            );
            f.gap(10.0);
            f.add(30.0, |ui, r| {
                let r = r.center(30.0, 30.0);
                let (gl, l) = if t.paused.is_some() { (g::PLAY, tr("Resume")) } else { (g::PAUSE, tr("Pause")) };
                ui.icon_button(r, gl, l, Act::TimerPause);
            });
            if st.cfg.studio.get("controls", 1) != 0 {
                f.add(28., |ui, r| {
                    ui.icon_button(r.center(27., 28.), g::STOP, "Stop timer", Act::TimerStop);
                });
                if let Some(t) = &st.track {
                    f.add(28., |ui, r| {
                        ui.icon_button(r.center(27., 28.), if t.playing { g::PAUSE } else { g::PLAY }, "Play / pause music", Act::Media(smooth_platform::media::Cmd::Toggle));
                    });
                }
            }
            f.gap(8.0);
        }
        Pill::Toast => {
            let Some(Toast { note: n, .. }) = &st.toast else { return };
            f.gap(16.0);
            f.add(32.0, |ui, r| match smooth_core::color::Color::parse(&n.body) {
                _ if !n.aumid.is_empty() || n.face.is_some() => ui.sender(n, r.center(34.0, 34.0)),
                Some(picked) => ui.p.fill(r.center(30.0, 30.0), 9.0, picked),
                None if n.app == smooth_core::APP => super::welcome::mark(ui, r.center(26.0, 26.0)),
                None => ui.p.icon(g::BELL, r, 20.0, c.dim),
            });
            f.gap(13.0);
            let body = n.body.replace('\n', " · ");
            let site = n.source.as_ref().map_or(0.0, |s| (f.sh.measure(s, 11.5, 400, None).0 + 10.0).min(165.0));
            let w = (f.sh.measure(&n.title, 13.5, 600, None).0 + site).max(f.sh.measure(&body, 12.5, 400, None).0).clamp(150.0, 330.0).ceil() + 2.0;
            f.add(w, |ui, r| {
                ui.headline(if n.title.is_empty() { &n.app } else { &n.title }, n.source.as_deref(), rect(r.x, 11.0, r.w, 20.0), 13.5);
                ui.text(if body.is_empty() { &n.app } else { &body }, rect(r.x, 31.0, r.w, 18.0), 12.5, 400, c.dim);
            });
            f.gap(8.0);
            f.add(30.0, |ui, r| {
                ui.icon_button(r.center(28.0, 28.0), g::CLOSE, tr("Dismiss"), Act::NoteDismiss(n.id));
            });
            f.gap(12.0);
        }
        Pill::Shot => {
            let Some((shot, item, place)) = st.shot.and_then(|s| Some((s, st.stash.get(s.id)?, shot_place(st)?))) else { return };
            f.gap(SHOT_GAP);
            f.add(place.w, |ui, r| {
                let r = r.center(place.w, place.h);
                match item.face().and_then(|p| st.icon(&format!("{}{p}", crate::icons::BIG))) {
                    Some(b) if !shot.away => {
                        ui.p.image(&b, r, SHOT_ROUND, 1.0);
                        ui.p.stroke(r, SHOT_ROUND, 1.0, c.line);
                    }
                    // Its place, until it is there.
                    _ => ui.p.fill(r, SHOT_ROUND, c.track),
                }
            });
            f.gap(11.0);
            let (title, sub) = (tr("Screenshot"), tr("Drag it anywhere"));
            let w = f.sh.measure(title, 13.0, 600, None).0.max(f.sh.measure(sub, 11.5, 400, None).0).ceil() + 2.0;
            f.add(w, |ui, r| {
                ui.text(title, rect(r.x, 6.0, r.w, 18.0), 13.0, 600, c.text);
                ui.text(sub, rect(r.x, 23.0, r.w, 16.0), 11.5, 400, c.dim);
            });
            f.gap(6.0);
        }
        Pill::Code => {
            let Some(k) = &st.code else { return };
            f.gap(18.0);
            f.icon(g::KEY, 14.0, c.dim);
            f.gap(9.0);
            f.text(&spaced(&k.digits), 16.0, 600, c.text);
            f.gap(10.0);
            f.icon(if k.copied { g::CHECK } else { g::COPY }, 14.0, if k.copied { c.good } else { c.dim });
            f.gap(18.0);
        }
        Pill::Volume => {
            let v = if st.sound.muted { 0.0 } else { st.sound.volume };
            f.gap(16.0);
            f.icon(volume_glyph(st), 16.0, c.text);
            f.gap(12.0);
            f.add(130.0, |ui, r| {
                ui.slider(r.center(r.w, 26.), v, None, "Volume", Slide::Volume);
            });
            f.gap(12.0);
            f.sized(&percent(v), "100%", 13.0, 600, c.text);
            f.gap(16.0);
        }
        Pill::Keyboard => {
            let Some(l) = st.keyboard.layout() else { return };
            f.gap(16.0);
            f.icon(g::KEYBOARD, 16.0, c.dim);
            f.gap(11.0);
            let w = f.wide(&l.name, 13.5, 600).min(230.0).ceil() + 1.0;
            f.add(w, |ui, r| ui.text(&l.name, r, 13.5, 600, c.text));
            f.gap(18.0);
        }
        Pill::Next(start, title) => {
            let min = (start - st.now + 59) / 60;
            f.gap(16.0);
            f.icon(g::CALENDAR, 15.0, c.accent);
            f.gap(10.0);
            let w = f.sh.measure(&title, 13.0, 600, None).0.min(210.0).ceil() + 1.0;
            f.add(w, |ui, r| ui.text(&title, r, 13.0, 600, c.text));
            f.gap(8.0);
            f.text(&if min > 0 { tr("in {}").replace("{}", &format!("{min} {}", tr("min"))) } else { tr("now").to_string() }, 12.5, 400, c.dim);
            f.gap(18.0);
        }
    }
}

/// `482913` → `482 913`.
pub fn spaced(d: &str) -> String {
    let n = d.chars().count();
    if n < 5 || d.contains(['-', ' ']) {
        return d.into();
    }
    d.chars().take(n / 2).chain([' ']).chain(d.chars().skip(n / 2)).collect()
}

/// A one-time code from a notification.
pub fn code(ui: &mut Ui) {
    let Some(k) = &ui.st.code else { return };
    let c = ui.c;
    let mut a = ui.p.area().inset(22.0, 20.0);
    let mut head = a.cut_top(22.0);
    ui.icon_button(head.cut_right(24.0), g::CLOSE, tr("Close"), Act::Close);
    ui.p.icon(g::KEY, head.cut_left(18.0), 14.0, c.dim);
    head.cut_left(8.0);
    ui.text(&tr("Code from {}").replace("{}", &k.from), head, 13.0, 400, c.dim);
    a.cut_top(16.0);
    let row = a.cut_top(60.0);
    let n = k.digits.chars().count();
    let half = if n >= 5 { n / 2 } else { n };
    let (w, gap, mid) = (((row.w - 16.0) / n as f32 - 6.0).min(48.0), 6.0, 14.0);
    let total = n as f32 * w + (n as f32 - 1.0) * gap + if half < n { mid - gap } else { 0.0 };
    let mut x = row.cx() - total / 2.0;
    for (i, ch) in k.digits.chars().enumerate() {
        let r = rect(x, row.y, w, row.h);
        ui.p.fill(r, 13.0, if k.copied { c.good.alpha(0.22) } else { c.card });
        ui.center(&ch.to_string(), r, 28.0, 600, if k.copied { c.good } else { c.text });
        x += w + if i + 1 == half { mid } else { gap };
    }
    let b = a.cut_bottom(38.0);
    let (gl, l) = if k.copied { (g::CHECK, tr("Copied")) } else { (g::COPY, tr("Copy")) };
    ui.button(b, Some(gl), l, if k.copied { Kind::Normal } else { Kind::Primary }, Act::CopyCode);
}

#[cfg(test)]
mod tests {
    fn plain() -> smooth_platform::util::SystemLook {
        smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None }
    }
    #[test]
    fn glass_ink_follows_the_actual_bar_at_minimum_opacity() {
        use super::*;
        let mut st = State::new(Default::default(), plain());
        for dark in [true, false] {
            st.pal = Palette::new(dark, st.accent, 0.3);
            for hue in 1..=9 {
                let mut previous = 0.;
                for opacity in [5, 20, 48, 49, 72, 100] {
                    st.cfg.studio.values.insert("finish".into(), 4);
                    st.cfg.studio.values.insert("opacity".into(), opacity);
                    st.cfg.studio.values.insert("tint".into(), hue);
                    let bar = crate::surface::bar_palette(&st);
                    assert_eq!(bar.dark, hue != 9);
                    assert!(bar.text.contrast(bar.solid) >= 4.5);
                    assert!(bar.tint.0.a > previous);
                    previous = bar.tint.0.a;
                    assert_eq!(crate::surface::palette(&st, &What::Settings(Page::Bar)), st.pal);
                }
            }
        }
    }
    #[test]
    fn studio_scopes_tint_and_uses_live_fields() {
        use super::*;
        let mut st = State::new(Default::default(), plain());
        st.cfg.studio.text.insert("hex".into(), "#402366".into());
        st.cfg.studio.values.insert("finish".into(), 2);
        assert_ne!(crate::surface::palette(&st, &What::Island(Island::Pill)), st.pal);
        assert_eq!(crate::surface::palette(&st, &What::Settings(Page::Bar)), st.pal);
        assert_eq!(crate::surface::palette(&st, &What::Home), st.pal);
        st.cfg.general.name = "Pin".into();
        st.cfg.studio.text.insert("silent".into(), "Hi {name} · {apps}".into());
        st.sound.muted = true;
        assert_eq!(greeting(&st), "Hi Pin · 0");
    }
    #[test]
    fn show_desktop_is_a_button_without_a_panel() {
        use super::*;
        let st = State::new(Default::default(), plain());
        assert!(matches!(whole(&st, Island::ShowDesktop), Some((_, Act::ShowDesktop))));
    }

    #[test]
    fn a_limit_says_whether_it_is_used_or_left() {
        use super::*;
        let says = |count| limit(&Ai { count, ..Default::default() }, 62.0);
        assert_eq!((says(Count::Used), says(Count::Left)), ("62% used".into(), "38% left".into()));
    }

    #[test]
    fn a_meter_is_painted_again_only_when_it_says_something_else() {
        use super::*;
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        (st.stats.mem_total, st.stats.mem_used) = (32 << 30, 8 << 30);
        let was = meters(&st);
        st.stats.mem_used += 1000;
        assert_eq!(meters(&st), was);
        st.stats.mem_used += 1 << 30;
        let now = meters(&st);
        assert_ne!(now[0], was[0]);
        assert_eq!(now[1..], was[1..]);
    }

    #[test]
    fn a_magnified_icon_leaves_its_dot_free() {
        use super::*;
        use smooth_core::config::Bar;
        let slot = rect(0.0, 0.0, SLOT, PILL_H);
        for size in [Bar::ICON_SIZE_MIN, 26.0, Bar::ICON_SIZE_MAX] {
            let big = size * crate::surface::GROWTH;
            let (icon, dot) = places(slot, size, Edge::Bottom);
            assert!(icon.bottom() <= dot && icon.bottom() - big < icon.y);
            let (icon, dot) = places(slot, size, Edge::Top);
            assert!(dot + 3.4 <= icon.y && icon.y + big > icon.bottom());
        }
    }

    #[test]
    fn the_island_says_only_what_it_shows() {
        use super::*;
        let mut st = State::new(Default::default(), plain());
        st.sound.volume = 0.4;
        let says = |st: &State| status(st).join(" · ");
        assert_eq!(says(&st), "Not connected · Volume 40%");
        st.battery = Some(smooth_platform::power::Battery { percent: 78, charging: false, plugged: false, saver: false, minutes: Some(125) });
        assert_eq!(says(&st), "Not connected · Volume 40% · 78%, 2h 5m left");
        (st.battery, st.sound.muted) = (None, true);
        assert_eq!(says(&st), "Not connected · Muted");
        st.net.name = "Lighthouse".into();
        st.cfg.status.show(Symbol::Sound, false);
        assert_eq!((says(&st), opens_quick(&st)), ("Lighthouse".into(), true));
        st.net.flight = true;
        assert_eq!(says(&st), "Airplane mode Lighthouse");
        st.cfg.status.show(Symbol::Network, false);
        st.in_use.microphone = vec!["C:\\Recorder.exe".into()];
        assert_eq!((symbols(&st), opens_quick(&st)), (vec![Symbol::Microphone], false), "a program that listens does not do so for ever");
        assert_eq!(says(&st), "Recorder is listening");
        // With nothing left the time stays, or there would be nothing to point at.
        let sh = smooth_compose::Gfx::fonts().unwrap();
        let ctx = Ctx { apps: 0, monitor: 1, w: 1920.0, h: 1080.0 };
        st.cfg.status.date = smooth_core::config::DateShows::Off;
        st.cfg.status.hidden = vec![Symbol::Clock];
        let whole = size(&st, &sh, ctx, Island::Status).0;
        st.cfg.status.hidden = Symbol::ALL.to_vec();
        let time = size(&st, &sh, ctx, Island::Status).0;
        assert!(time > 40.0 && time < whole, "{time} {whole}");
    }
    #[test]
    fn a_battery_stands_out_when_something_is_up() {
        use super::*;
        let c = State::new(Default::default(), plain()).pal;
        let look = |percent, charging, plugged, saver| {
            let b = smooth_platform::power::Battery { percent, charging, plugged, saver, minutes: None };
            (battery_glyph(&b), battery_color(&b, &c, c.text))
        };
        assert_eq!(look(48, false, false, false), (g::BATTERY[5], c.text));
        assert_eq!(look(62, true, true, false), (g::CHARGING[6], c.good));
        assert_eq!(look(100, false, true, false), (g::CHARGING[10], c.text), "full and plugged in all day is no news");
        assert_eq!(look(18, false, false, true), (g::SAVER[2], c.warn));
        assert_eq!(look(8, false, false, true), (g::SAVER[1], c.bad), "nearly empty counts for more");
    }
    #[test]
    fn codes_are_split_in_half() {
        assert_eq!(super::spaced("482913"), "482 913");
        assert_eq!(super::spaced("1234"), "1234");
        assert_eq!(super::spaced("AB-12-CD"), "AB-12-CD");
    }
}
