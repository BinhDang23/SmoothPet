//! The Pill's expanded surface. Reuse the shell's media sessions, window
//! handles, clock and actions so changes appear in Home and Quick too.
use super::bar::{percent, volume_glyph};
use crate::state::*;
use crate::ui::*;
use smooth_core::color::Color;
use smooth_core::config::Island;
use smooth_core::date::countdown;
use smooth_core::{rect, Rect};

use crate::local::label as loc;
pub const TABS: u8 = 6;
pub fn size(ctx: Ctx) -> (f32, f32) {
    (492f32.min(ctx.w - 24.), 364.)
}
pub fn title(st: &State, w: &smooth_platform::wins::Win) -> String {
    let private = st.cfg.studio.get("private", 0) != 0;
    if !private && !w.title.is_empty() {
        return w.title.clone();
    }
    st.owner.get(&w.hwnd).map(|id| st.app_name(id)).filter(|n| !n.is_empty()).unwrap_or_else(|| std::path::Path::new(&w.exe).file_stem().unwrap_or_default().to_string_lossy().into_owned())
}
fn badge(ui: &mut Ui, r: Rect, icon: char, label: &str, act: Act, col: Color) {
    let label = loc(label);
    ui.p.fill_gradient(r, 13., &[(0., ui.c.card), (1., ui.c.accent.alpha(0.08))], false);
    ui.p.icon(icon, rect(r.x, r.y + 5., r.w, r.h - 25.), 16., col);
    ui.center(label, rect(r.x + 2., r.bottom() - 21., r.w - 4., 17.), 11.5, 550, ui.c.text);
    ui.spot(r, label, 13., act);
}
fn shortcut(ui: &mut Ui, r: Rect, icon: char, label: &str, act: Act) {
    let label = loc(label);
    let s = ui.icon_button(r.center(30., 30.), icon, label, act);
    s.tip = Some(label.into());
}
/// The page of running tasks, which the star opens and which has no tab.
pub const TASKS: u8 = 6;
pub fn draw(ui: &mut Ui) {
    let st = ui.st;
    let mut a = ui.p.area().inset(14., 14.);
    if st.deck.0 == TASKS {
        return super::tasks::draw(ui, a);
    }
    let mut header = a.cut_top(36.);
    shortcut(ui, header.cut_right(32.), g::CLOSE, "Collapse", Act::Close);
    shortcut(ui, header.cut_right(34.), g::SETTINGS, "Pill settings", Act::Open(What::Settings(Page::Islands)));
    header.cut_right(10.);
    let labels = ["Now", "Apps", "Tools", "Alerts", "Live", "Today"];
    let icons = [g::PLAY, g::APPS, g::SLIDERS, g::BELL, g::SPEED, g::CALENDAR];
    let vi = smooth_core::i18n::language_code() == "vi";
    let short = ["Hiện tại", "Apps", "Công cụ", "Tin", "Tiến độ", "Ngày"];
    let tabs: Vec<_> = labels
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let title = if vi && header.w < 370. { short[i].to_owned() } else { loc(n).to_owned() };
            (title, st.deck.0 == i as u8, Act::Deck(i as u8, 0))
        })
        .collect();
    if header.w >= 318. {
        ui.segments(header, &tabs);
    } else {
        for (i, r) in header.columns(labels.len(), 2.).into_iter().enumerate() {
            if i == st.deck.0 as usize {
                ui.p.fill(r, 10., ui.c.raised);
            }
            shortcut(ui, r, icons[i], loc(labels[i]), Act::Deck(i as u8, 0));
        }
    }
    a.cut_top(12.);
    match st.deck.0 {
        1 => windows(ui, a),
        2 => tools(ui, a),
        3 | 4 => feed(ui, a),
        5 => today(ui, a),
        _ => now(ui, a),
    }
}
fn now(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let card = a.cut_top(116.);
    if st.track.is_some() {
        super::home::media(ui, card);
    } else {
        let w = st.wins.iter().find(|w| w.hwnd == st.active).or(st.wins.first());
        let hue = c.accent.mix(smooth_core::color::rgb(0x5ddfce), 0.26);
        ui.p.fill_gradient(card, 18., &[(0., hue.alpha(0.23)), (1., c.accent.alpha(0.07))], true);
        let mut r = card.inset(15., 15.);
        let img = r.cut_left(62.).center(60., 60.);
        ui.p.fill(img, 17., c.raised);
        let mut act = Act::Toggle(What::Start);
        let mut text = loc("Start and search").to_string();
        if let Some(w) = w {
            text = title(st, w);
            act = Act::Window(w.hwnd);
            if let Some(id) = st.owner.get(&w.hwnd) {
                ui.picture(&IconRef::App(id.clone()), img.center(40., 40.));
            } else {
                ui.p.icon(g::WINDOW, img, 26., c.text);
            }
        } else {
            ui.p.icon(g::SEARCH, img, 23., c.accent);
        }
        let tile = ui.spot(card, &text, 17., act);
        tile.tip = Some("Open".into());
        r.cut_left(15.);
        ui.text(loc(if w.is_some() { "CURRENT WINDOW" } else { "WORKSPACE" }), r.cut_top(21.), 11., 650, hue);
        ui.text(&text, r.cut_top(32.), 16., 650, c.text);
        let label = format!("{} {}   ·   {} {}", st.wins.len(), loc("windows"), st.todos.iter().filter(|t| !t.done).count(), loc("tasks left"));
        ui.text(&label, r.cut_top(24.), 12.5, 450, c.dim);
    }
    a.cut_top(8.);
    let mut v = a.cut_top(36.);
    shortcut(ui, v.cut_left(36.), volume_glyph(st), "Mute / unmute", Act::Mute);
    shortcut(ui, v.cut_right(36.), g::SLIDERS, "Audio mixer", Act::Open(What::Quick(Quick::Sound)));
    let level = if st.sound.muted { 0. } else { st.sound.volume };
    ui.center(&percent(level), v.cut_right(44.), 12., 600, c.text);
    ui.slider(v.inset(6., 4.), level, None, "Volume", Slide::Volume);
    a.cut_top(9.);
    let card = a.cut_top(54.);
    ui.p.fill(card, 15., c.card);
    let mut r = card.inset(9., 6.);
    if let Some(t) = &st.timer {
        let left = t.left().as_secs_f32();
        let dial = r.cut_left(42.);
        ui.button(r.cut_right(55.).inset(2., 5.), None, loc("+5 min"), Kind::Normal, Act::TimerExtend);
        ui.p.ring(dial.cx(), dial.cy(), 14., 3., (left / t.total.max(1) as f32).clamp(0., 1.), c.accent, c.track);
        shortcut(ui, r.cut_right(37.), g::STOP, "Stop timer", Act::TimerStop);
        shortcut(ui, r.cut_right(37.), if t.paused.is_some() { g::PLAY } else { g::PAUSE }, "Pause / resume", Act::TimerPause);
        ui.text(&format!("{}   {}", loc(if t.focus { "Focus" } else { "Timer" }), countdown(left.ceil() as i64)), r.inset(6., 0.), 14., 600, c.text);
    } else {
        let private = st.cfg.studio.get("private", 0) != 0;
        let (icon, label, act) = if let Some(n) = st.notes.first().filter(|_| st.cfg.home.notifications) {
            (g::BELL, if private { format!("{} {}", st.notes.len(), loc("notifications")) } else { format!("{}  ·  {}", n.whole_sender(), n.title) }, Act::Deck(3, 0))
        } else if let Some((i, t)) = st.todos.iter().enumerate().find(|(_, t)| st.cfg.home.todo && !t.done && t.day <= st.today()) {
            shortcut(ui, r.cut_right(34.), g::CHECK, "Mark complete", Act::TodoDone(i));
            (g::TODO, if private { loc("Tasks due").into() } else { t.text.clone() }, Act::Tab(Tab::Todo))
        } else {
            (g::FOCUS, format!("{}  ·  {} {}", loc("Focus"), st.cfg.home.focus_minutes, if smooth_core::i18n::language_code() == "vi" { "phút" } else { "min" }), Act::Focus)
        };
        ui.spot(r, &label, 12., act);
        ui.p.icon(icon, r.cut_left(40.), 18., c.accent);
        ui.p.icon(g::RIGHT, r.cut_right(24.), 11., c.dim);
        ui.text(&label, r.inset(6., 0.), 13., 550, c.text);
    }
    a.cut_top(11.);
    for (r, (ic, name, act)) in a.columns(5, 6.).into_iter().zip([
        (g::HOME, "Home", Act::Open(What::Home)),
        (g::SEARCH, "Search", Act::Open(What::Start)),
        (g::APPS, "Windows", Act::Deck(1, 0)),
        (g::TIMER, "5 min", if st.timer.is_none() { Act::Timer(300) } else { Act::Open(What::Home) }),
        (g::SLIDERS, "Quick", Act::Open(What::Quick(Quick::Main))),
    ]) {
        badge(ui, r, ic, if name == "5 min" && st.timer.is_some() { "Timer" } else { name }, act, c.dim);
    }
}
fn windows(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let pages = st.wins.len().div_ceil(4).max(1);
    let page = st.deck.1.min(pages - 1);
    let mut titlebar = a.cut_top(30.);
    if page + 1 < pages {
        shortcut(ui, titlebar.cut_right(34.), g::RIGHT, "Next page", Act::Deck(1, page + 1));
    }
    if page > 0 {
        shortcut(ui, titlebar.cut_right(34.), g::LEFT, "Previous page", Act::Deck(1, page - 1));
    }
    ui.text(&format!("{} {}    ·    {} / {}", st.wins.len(), loc("open windows"), page + 1, pages), titlebar.inset(6., 0.), 12.5, 550, c.dim);
    let mut rows = a.cut_top(202.);
    if st.wins.is_empty() {
        ui.center(loc("No open windows"), rows, 14., 500, c.dim);
    }
    for w in st.wins.iter().skip(page * 4).take(4) {
        let mut r = rows.cut_top(50.).inset(0., 2.);
        let active = w.hwnd == st.active;
        ui.p.fill(r, 13., if active { c.accent.alpha(0.2) } else { c.card });
        r = r.inset(6., 0.);
        shortcut(ui, r.cut_right(32.), g::CLOSE, "Close window", Act::CloseWindow(w.hwnd));
        let id = st.owner.get(&w.hwnd);
        if let Some(id) = id {
            shortcut(ui, r.cut_right(32.), g::MORE, "App actions", Act::Open(What::Menu(Menu::App(id.clone()))));
        }
        let text = title(st, w);
        let s = ui.spot(r, &text, 10., Act::Window(w.hwnd));
        if let Some(id) = id {
            s.alt = Act::Open(What::Menu(Menu::App(id.clone())));
        }
        let pic = r.cut_left(42.);
        if let Some(id) = id {
            ui.picture(&IconRef::App(id.clone()), pic.center(26., 26.));
        } else {
            ui.p.icon(g::WINDOW, pic, 17., c.dim);
        }
        if w.minimized {
            ui.p.icon('\u{E921}', r.cut_right(22.), 10., c.faint);
        }
        ui.text(&text, r.inset(4., 0.), 13., 550, c.text);
    }
    a.cut_top(6.);
    let mem = st.stats.mem_used as f32 / st.stats.mem_total.max(1) as f32;
    for (r, (icon, label, act)) in a.columns(3, 6.).into_iter().zip([
        (g::CPU, format!("CPU  {}", percent(st.stats.cpu)), Act::Open(What::Widget(Island::Cpu))),
        (g::MEMORY, format!("RAM  {}", percent(mem)), Act::Open(What::Widget(Island::Memory))),
        (g::SPEED, "Task Manager".into(), Act::Url(smooth_platform::util::system("taskmgr.exe"))),
    ]) {
        badge(ui, r, icon, &label, act, c.accent);
    }
}
fn tools(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let muted = st.cfg.alerts.do_not_disturb;
    let cursor = st.cfg.studio.get("cursor", 0) != 0;
    let toggle = |f: fn(&mut smooth_core::config::Config)| Act::Set(std::rc::Rc::new(f));
    let cards = [
        (g::SEARCH, "Start", Act::Open(What::Start), false),
        (g::STASH, "Clipboard", Act::Open(What::Clips), false),
        (g::PICKER, "Pick colour", Act::ColorPicker, false),
        (g::SCREEN, "Desktop", Act::ShowDesktop, false),
        (g::WIFI[4], "Wi-Fi", Act::Open(What::Quick(Quick::Wifi)), false),
        (g::BLUETOOTH, "Bluetooth", Act::Open(What::Quick(Quick::Bluetooth)), false),
        (g::HEADPHONES, "Sound", Act::Open(What::Quick(Quick::Sound)), false),
        (g::MOON, if muted { "DND on" } else { "DND off" }, toggle(|c| c.alerts.do_not_disturb ^= true), muted),
        (g::CALENDAR, "Home", Act::Open(What::Home), false),
        (g::BRUSH, "Pet", Act::Open(What::Settings(Page::Pet)), false),
        (
            g::MOUSE,
            if cursor { "Cursor on" } else { "Cursor off" },
            toggle(|c| {
                let v = c.studio.get("cursor", 0);
                c.studio.values.insert("cursor".into(), (v == 0) as i32);
            }),
            cursor,
        ),
        (g::SETTINGS, "Settings", Act::Gear, false),
    ];
    for row in cards.chunks(4) {
        for (r, (ic, name, act, on)) in a.cut_top(72.).inset(0., 3.).columns(4, 6.).into_iter().zip(row) {
            badge(ui, r, *ic, name, act.clone(), if *on { c.good } else { c.text });
        }
    }
    a.cut_top(12.);
    if let Some(t) = &st.timer {
        let mut line = a;
        ui.button(line.cut_right(76.).inset(2., 7.), None, loc("+5 min"), Kind::Normal, Act::TimerExtend);
        ui.button(line.cut_right(80.).inset(2., 7.), None, loc("Stop"), Kind::Normal, Act::TimerStop);
        ui.button(line.cut_right(92.).inset(2., 7.), None, loc(if t.paused.is_some() { "Resume" } else { "Pause" }), Kind::Primary, Act::TimerPause);
        ui.text(&countdown(t.left().as_secs() as i64), line.inset(10., 0.), 20., 600, c.text);
    } else {
        for (r, (name, act)) in a.columns(4, 6.).into_iter().zip([("5 min", Act::Timer(300)), ("15 min", Act::Timer(900)), ("30 min", Act::Timer(1800)), ("Focus", Act::Focus)]) {
            ui.button(r.inset(0., 6.), None, loc(name), if name == "Focus" { Kind::Primary } else { Kind::Normal }, act);
        }
    }
}

fn today(ui: &mut Ui, mut a: Rect) {
    use super::bar::{battery_glyph, degrees, net_glyph, sky_glyph};
    use smooth_core::date::minutes;
    let (st, c) = (ui.st, ui.c);
    let private = st.cfg.studio.get("private", 0) != 0;
    let day = st.today();
    let sky = a.cut_top(82.);
    let tone = c.accent.mix(smooth_core::color::rgb(0x36ccb2), 0.48);
    ui.p.fill_gradient(sky, 17., &[(0., c.accent.alpha(0.29)), (1., tone.alpha(0.12))], true);
    let mut r = sky.inset(15., 10.);
    let mut date = r.cut_left(r.w * 0.45);
    ui.spot(date, loc("Calendar"), 11., Act::Open(What::Home));
    ui.text(&st.clock(minutes(st.now)), date.cut_top(36.), 23., 650, c.text);
    ui.text(&format!("{}  ·  {:02}/{:02}", smooth_core::i18n::weekday(day.weekday()), day.d, day.m), date, 12.5, 500, c.dim);
    let mut w = r;
    ui.spot(r, loc("Weather"), 11., Act::Open(if st.cfg.weather.town.is_some() || st.weather.is_some() { What::Weather } else { What::Settings(Page::Feeds) }));
    ui.p.icon(g::RIGHT, w.cut_right(20.), 12., c.dim);
    if let Some(data) = &st.weather {
        let icon = w.cut_left(48.);
        ui.center(sky_glyph(data.sky, data.day), icon, 27., 500, c.text);
        ui.text(&degrees(st, data.temp), w.cut_top(35.), 22., 620, c.text);
        let town = st.cfg.weather.town.as_ref().filter(|_| !private).map_or(loc("Weather"), |t| t.name.as_str());
        ui.text(town, w, 12.5, 500, c.dim);
    } else {
        ui.p.icon(g::SUN, w.cut_left(32.), 19., tone);
        ui.text(loc(if st.cfg.weather.town.is_some() { "Waiting for weather data" } else { "Choose your location" }), w, 12., 550, c.text);
    }
    a.cut_top(8.);
    let event = st.cfg.home.calendar.then(|| st.agenda(day).into_iter().find(|e| e.0 >= st.now || e.1 > st.now)).flatten();
    let task = st.todos.iter().enumerate().find(|(_, t)| st.cfg.home.todo && !t.done);
    for id in 0..2 {
        let row = a.cut_top(49.);
        ui.p.fill(row, 13., c.card);
        let mut r = row.inset(7., 4.);
        let (caption, title, icon, action) = if id == 0 {
            let (time, title) = event.as_ref().map_or_else(
                || (loc("Calendar").to_string(), loc("Open calendar").to_string()),
                |e| {
                    let time = if minutes(e.0) == 0 { loc("Today").to_string() } else { st.clock(minutes(e.0)) };
                    (time, if private { loc("Scheduled event").into() } else { e.2.clone() })
                },
            );
            (time, title, g::CALENDAR, Act::Open(if st.cfg.home.calendar { What::Home } else { What::Settings(Page::Home) }))
        } else {
            let title = if let Some((i, t)) = task {
                shortcut(ui, r.cut_right(34.), g::CHECK, loc("Mark complete"), Act::TodoDone(i));
                if private {
                    loc("Open tasks").to_string()
                } else {
                    t.text.clone()
                }
            } else {
                loc("Open tasks").to_string()
            };
            (loc("Tasks").to_string(), title, g::TODO, if st.cfg.home.todo { Act::Tab(Tab::Todo) } else { Act::Open(What::Settings(Page::Home)) })
        };
        ui.spot(r, &title, 10., action);
        ui.p.icon(icon, r.cut_left(33.), 16., c.accent);
        ui.text(&caption, r.cut_left(84.), 12., 600, c.dim);
        ui.p.icon(g::RIGHT, r.cut_right(22.), 11., c.faint);
        ui.text(&title, r, 13., 550, c.text);
        a.cut_top(7.);
    }
    a.cut_top(9.);
    let power = st.battery.map_or((g::POWER, loc("Power").to_string()), |b| (battery_glyph(&b), format!("{}%", b.percent)));
    let visit = st.cfg.studio.get("world", 1) != 0 && st.cfg.studio.get("cursor", 0) != 0 && st.cfg.studio.get("hide", 0) == 0 && st.cfg.bar.zone(Island::Pet).is_some();
    for (r, (icon, label, act)) in a.columns(5, 6.).into_iter().zip([
        (net_glyph(st), "Wi-Fi", Act::Open(What::Quick(Quick::Wifi))),
        (power.0, power.1.as_str(), Act::Open(What::Quick(Quick::Power))),
        (g::CAMERA, loc("Capture"), Act::Url("ms-screenclip:".into())),
        (g::DOWNLOAD, loc("Downloads"), Act::Url("shell:Downloads".into())),
        (g::MOUSE, loc(if visit { "Visit" } else { "PetCursor" }), if visit { Act::Cursor("visit") } else { Act::Open(What::Settings(Page::Cursor)) }),
    ]) {
        badge(ui, r, icon, label, act, tone.mix(c.text, 0.4));
    }
}
fn feed(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let live = st.deck.0 == 4;
    let private = st.cfg.studio.get("private", 0) != 0;
    let count = if live {
        st.live.len()
    } else if st.cfg.home.notifications {
        st.notes.len()
    } else {
        0
    };
    let first = st.deck.1.min(count.saturating_sub(6));
    let title = if live { crate::local::label("Live Activities") } else { smooth_core::i18n::tr("Notifications") };
    let mut head = a.cut_top(28.);
    if count > 6 {
        let tab = st.deck.0;
        if first + 6 < count {
            shortcut(ui, head.cut_right(32.), g::RIGHT, "Later", Act::Deck(tab, first + 1));
        }
        if first > 0 {
            shortcut(ui, head.cut_right(32.), g::LEFT, "Earlier", Act::Deck(tab, first - 1));
        }
        ui.right(&format!("{}–{} / {}", first + 1, first + 6, count), head.cut_right(96.), 12., 500, c.dim);
    }
    ui.text(title, head.inset(5., 0.), 13., 650, c.text);
    if count == 0 {
        let text = if live && st.cfg.studio.get("live", 1) == 0 {
            "Live Activities is off"
        } else if live {
            "No active jobs"
        } else if !st.cfg.home.notifications {
            "Turn on Notifications in Home panel"
        } else if st.notes_denied {
            "Allow access in Windows settings"
        } else {
            "No notifications"
        };
        ui.empty(a, if live { g::SPEED } else { g::BELL }, crate::local::label(smooth_core::i18n::tr(text)), "");
        return;
    }
    let h = a.h / 6.;
    for j in first..count.min(first + 6) {
        let row = a.cut_top(h).inset(0., 1.8);
        ui.p.fill(row, 11., c.card);
        let mut q = row.inset(6., 1.);
        if live {
            let job = &st.live[j];
            let download = job.name == "Download";
            let open = if download { "shell:Downloads".into() } else { smooth_platform::util::system("taskmgr.exe") };
            let link = loc(if download { "Open Downloads" } else { "Open Task Manager" });
            let target = ui.spot(row, link, 11., Act::Url(open));
            target.tip = Some(link.into());
            if !private {
                target.alt = Act::Copy(job.detail.clone());
            }
            ui.p.icon(if download { g::DOWNLOAD } else { g::RIGHT }, q.cut_right(23.), 13., c.dim);
            ui.p.icon(g::SPEED, q.cut_left(33.), 15., c.accent);
            let mut line = q.cut_top(19.);
            ui.right(&job.progress.map_or(crate::local::label("Running").into(), |p| format!("{p}%")), line.cut_right(78.), 12., 600, c.accent);
            ui.text(crate::local::label(&job.name), line, 13., 600, c.text);
            ui.text(if private { "•••" } else { &job.detail }, q, 11.5, 450, c.dim);
            if let Some(progress) = job.progress {
                ui.p.fill(rect(row.x + 10., row.bottom() - 2.5, (row.w - 20.) * progress as f32 / 100., 2.), 1., c.accent);
            }
        } else {
            let n = &st.notes[j];
            ui.icon_button(q.cut_right(31.).center(26., 26.), g::CLOSE, smooth_core::i18n::tr("Dismiss"), Act::NoteDismiss(n.id));
            let label = if private || n.title.is_empty() { n.app.clone() } else { n.title.clone() };
            if !private && !n.body.is_empty() {
                shortcut(ui, q.cut_right(32.), g::COPY, loc("Copy message"), Act::Copy(n.body.clone()));
            }
            ui.spot(q, &label, 10., Act::NoteOpen(n.id));
            ui.sender(n, q.cut_left(32.).center(23., 23.));
            q.cut_left(4.);
            ui.text(&label, q.cut_top(19.), 12.8, 600, c.text);
            ui.text(&if private || n.body.is_empty() { n.app.clone() } else { n.body.replace(['\r', '\n'], " ") }, q, 11.6, 450, c.dim);
        }
    }
}
#[test]
fn six_notifications_and_scroll() {
    let mut st = crate::ui::tests::state();
    let e = crate::ui::tests::Easel::new();
    st.cfg.home.notifications = true;
    st.notes = (1..=8)
        .map(|id| smooth_platform::notify::Note {
            id,
            app: "Mail".into(),
            aumid: String::new(),
            title: format!("Alert {id}"),
            body: "Test".into(),
            at: 0,
            face: None,
            link: None,
            source: None,
            tray: None,
        })
        .collect();
    for offset in [0, 1, 2, 30] {
        st.deck = (3, offset);
        let a = e.draw(&st, crate::ui::tests::screen(1080.), (436., 364.), draw);
        let ids: Vec<_> = a.spots.iter().filter_map(|s| if let Act::NoteOpen(n) = s.act { Some(n) } else { None }).collect();
        assert_eq!(ids.len(), 6);
        assert_eq!(ids[0], 1 + offset.min(2) as u32);
    }
}

#[test]
fn live_actions_and_secondary_controls() {
    use crate::ui::tests::*;
    let mut st = state();
    let e = Easel::new();
    let ctx = screen(1080.);
    st.live = vec![crate::activity::Item { name: "Download".into(), detail: "example.part".into(), progress: Some(64) }];
    for tab in 0..TABS {
        st.deck = (tab, 0);
        for width in [384., 436., 492.] {
            let out = e.draw(&st, ctx, (width, 364.), draw);
            for id in 0..TABS {
                assert!(out.spots.iter().any(|s| matches!(s.act,Act::Deck(t,0) if t==id)));
            }
            for s in &out.spots {
                assert!(s.r.x >= 0. && s.r.y >= 0. && s.r.right() <= width + 0.1 && s.r.bottom() <= 364.1 && s.r.h > 0. && s.r.w > 0., "tab {tab} {}", s.label);
            }
            if tab == 4 {
                assert!(out.spots.iter().any(|s| matches!(&s.act,Act::Url(t) if t=="shell:Downloads") && matches!(s.alt, Act::Copy(_))));
            }
            if tab == 5 {
                assert!(out.spots.iter().any(|s| matches!(s.act, Act::Open(What::Quick(Quick::Power)))));
            }
        }
    }
    st.cfg.studio.values.insert("private".into(), 1);
    st.deck = (4, 0);
    assert!(!e.draw(&st, ctx, size(ctx), draw).spots.iter().any(|s| matches!(s.alt, Act::Copy(_))));
    st.deck = (5, 0);
    assert_eq!(super::watch(&st, &What::Widget(Island::Pill)) & super::topic::MEDIA, 0);
    assert_ne!(super::watch(&st, &What::Widget(Island::Pill)) & super::topic::WEATHER, 0);
    let empty = e.draw(&st, ctx, (400., 376.), |ui| super::widgets::draw(ui, &What::Weather));
    assert!(empty.spots.iter().any(|s| matches!(s.act, Act::Open(What::Settings(Page::Feeds)))));
}
#[test]
fn timer_extension_preserves_pause_and_focus() {
    use std::time::{Duration, Instant};
    let mut t = Timer { total: 120, ends: Instant::now(), focus: true, paused: Some(Duration::from_secs(12)) };
    t.extend_five();
    assert!(t.focus && t.total == 420 && t.paused == Some(Duration::from_secs(312)));
    t.paused = None;
    t.ends = Instant::now() + Duration::from_secs(90);
    let end = t.ends;
    t.extend_five();
    assert!(t.total == 720 && t.ends == end + Duration::from_secs(300));
}
