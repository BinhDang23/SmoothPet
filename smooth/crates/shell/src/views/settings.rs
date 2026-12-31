//! Settings. Each page is a list of rows; every change applies at once.
use super::bar::{limit, utc};
use super::welcome::mark;
use crate::local::label as vi;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::*;
use smooth_core::date::minutes;
use smooth_core::i18n::{english, percent, plural, tr};
#[path = "guide.rs"]
mod guide;
use smooth_core::search::mentions;
use smooth_core::tasks::Aside;
use smooth_core::usage::seats;
use smooth_core::{rect, Rect};
use std::rc::Rc;

pub const W: f32 = 880.0;
pub const H: f32 = 620.0;
const NAV: f32 = 216.0;
const ROW_PAD: f32 = 16.0;
const ROW_RADIUS: f32 = 14.0;

fn page(p: Page) -> (char, &'static str) {
    match p {
        Page::General => (g::SETTINGS, tr("General")),
        Page::Look => (g::BRUSH, tr("Appearance")),
        Page::Bar => (g::BAR, tr("Bar")),
        Page::Pet => (g::BRUSH, vi("Pet Setting")),
        Page::Cursor => (g::SLIDERS, vi("PetCursor Setting")),
        Page::Islands => (g::ISLANDS, tr("Islands")),
        Page::Apps => (g::APPS, tr("Apps and windows")),
        Page::Home => (g::HOME, tr("Home panel")),
        Page::Quick => (g::SLIDERS, tr("Quick settings")),
        Page::Search => (g::SEARCH, tr("Start and search")),
        Page::Alerts => (g::BELL, tr("Notifications")),
        Page::Keys => (g::KEYBOARD, tr("Shortcuts")),
        Page::Ai => (g::BOLT, tr("AI limits")),
        Page::Feeds => (g::GLOBE, tr("Weather and accounts")),
        Page::Privacy => (g::SHIELD, tr("Privacy")),
        Page::Guide => ('\u{E82D}', guide::lang("User guide", "Hướng dẫn")),
        Page::About => (g::INFO, tr("About")),
    }
}

pub fn draw(ui: &mut Ui, p: Page) {
    let c = ui.c;
    let mut a = ui.p.area();
    let mut nav = a.cut_left(NAV).inset(12.0, 14.0);
    let mut top = nav.cut_top(46.0);
    top.cut_left(8.0);
    mark(ui, top.cut_left(22.0).center(20.0, 20.0));
    top.cut_left(10.0);
    ui.text(smooth_core::APP, top, 15.0, 600, c.text);
    nav.cut_top(4.0);
    ui.field(nav.cut_top(34.0), Field::Find, tr("Find a setting"), Some(g::SEARCH), 13.0);
    nav.cut_top(8.0);
    let step = (nav.h / Page::ALL.len() as f32).min(38.0);
    let finding = finding(ui.st);
    for x in Page::ALL {
        let r = nav.cut_top(step).inset(0.0, 1.0);
        let on = x == p && !finding;
        let (gl, name) = page(x);
        if on {
            ui.out.ring = Some((r, 12.0));
        }
        ui.spot(r, name, 12.0, Act::Open(What::Settings(x))).role = Role::Radio(on);
        let mut q = r.inset(11.0, 0.0);
        ui.p.icon(gl, q.cut_left(18.0), 15.0, if on { c.accent } else { c.dim });
        q.cut_left(11.0);
        ui.text(name, q, 13.0, if on { 600 } else { 400 }, c.text);
        if x == Page::About && ui.st.update.newer().is_some() {
            ui.p.circle(r.right() - 14.0, r.cy(), 3.5, c.accent);
        }
    }
    ui.p.fill(rect(a.x, a.y + 16.0, 1.0, a.h - 32.0), 0.0, c.line);
    let mut a = a.inset(26.0, 16.0);
    let mut head = a.cut_top(42.0);
    ui.icon_button(head.cut_right(34.0).center(32.0, 32.0), g::CLOSE, tr("Close"), Act::Close);
    ui.icon_button(head.cut_right(34.).center(32., 32.), '\u{E921}', "Minimize to bar", Act::MinimizeSettings).tip = Some("Minimize to bar".into());
    ui.text(if finding { tr("Find a setting") } else { page(p).1 }, head, 20.0, 600, c.text);
    a.cut_top(8.0);
    if p == Page::Guide && !finding {
        guide::header(ui, &mut a);
    }
    // Measure the page by laying it out without painting.
    let h = 1e5 - fill(ui, rect(0.0, 0.0, a.w, 1e5), true, p);
    if finding && h == 0.0 {
        ui.center(tr("Nothing found"), a.center(a.w, 60.0), 13.5, 400, c.dim);
    }
    ui.out.body = Some((a, h + 12.0));
}

pub fn body(ui: &mut Ui, p: Page) {
    let a = ui.p.area();
    fill(ui, a, false, p);
}

/// Whether something is looked for, instead of a page being shown.
pub fn finding(st: &State) -> bool {
    !st.draft(Field::Find).trim().is_empty()
}
/// The rows of a page, or those of all pages that have to do with what is looked for. Returns the height that is left.
fn fill(ui: &mut Ui, a: Rect, dry: bool, p: Page) -> f32 {
    let mut l = List { ui, a, dry, warn: false, lost: None, find: None };
    if !finding(l.ui.st) {
        rows(&mut l, p);
        return l.a.h;
    }
    for p in Page::ALL {
        l.find = Some(Find { page: Some(p), section: "" });
        rows(&mut l, p);
    }
    l.a.h
}

struct List<'u, 'a, 'p> {
    ui: &'u mut Ui<'a, 'p>,
    a: Rect,
    dry: bool,
    /// What the next row says below its title is a warning.
    warn: bool,
    /// The islands without room on the screen the settings are on, once somebody has asked.
    lost: Option<Vec<Island>>,
    /// Set while only the rows are wanted that have to do with what is looked for.
    find: Option<Find>,
}
struct Find {
    /// Whose name goes above the next row; none once it stands there.
    page: Option<Page>,
    section: &'static str,
}

type Pick<'x> = (&'x str, bool, Change);

impl List<'_, '_, '_> {
    fn section(&mut self, s: &'static str) {
        let s = vi(s);
        if let Some(f) = &mut self.find {
            f.section = s;
            return;
        }
        self.a.cut_top(8.0);
        let r = self.a.cut_top(28.0);
        if !self.dry {
            self.ui.text(s, r.inset(4.0, 0.0), 12.5, 600, self.ui.c.dim);
        }
    }
    /// Whether this row has to do with what is looked for. Above the first one of a page goes the name of the page.
    fn wanted(&mut self, title: &str, sub: &str) -> bool {
        let Some(f) = &mut self.find else { return true };
        // Those who read about a setting in English find it in every language.
        let texts = [title, sub, f.section].map(|t| [t, english(t).unwrap_or("")]).concat();
        if !mentions(self.ui.st.draft(Field::Find), &texts) {
            return false;
        }
        if let Some(p) = f.page.take() {
            self.a.cut_top(8.0);
            let r = self.a.cut_top(28.0);
            if !self.dry {
                let (name, c) = (page(p).1, self.ui.c);
                let w = self.ui.p.measure(name, 12.5, 600) + 30.0;
                let r = rect(r.x - 4.0, r.y, w, r.h);
                self.ui.spot(r, name, 9.0, Act::Open(What::Settings(p)));
                self.ui.text(name, r.inset(8.0, 0.0), 12.5, 600, c.dim);
                self.ui.p.icon(g::RIGHT, rect(r.right() - 20.0, r.y, 12.0, r.h), 9.0, c.dim);
            }
        }
        true
    }
    /// Inline controls use the padded content area. A switch uses the entire card.
    fn row(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        self.card(title, sub, ctl).map(|r| r.inset(ROW_PAD, 0.0))
    }
    fn card(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        let warn = std::mem::take(&mut self.warn);
        let (title, sub) = (vi(title), vi(sub));
        if !self.wanted(title, sub) {
            return None;
        }
        // Away from its page a row says where it belongs. There is a network island and a symbol for the network.
        let sub = self.find.as_ref().filter(|_| sub.is_empty()).map_or(sub, |f| f.section);
        let r = self.a.cut_top(if sub.is_empty() { 50.0 } else { 62.0 }).inset(0.0, 3.0);
        if self.dry {
            return None;
        }
        let c = self.ui.c;
        self.ui.p.fill(r, ROW_RADIUS, c.card);
        let q = r.inset(ROW_PAD, 0.0);
        let w = q.w - ctl - 14.0;
        if sub.is_empty() {
            self.ui.text(title, rect(q.x, q.y, w, q.h), 13.5, 400, c.text);
        } else {
            self.ui.text(title, rect(q.x, q.y + 9.0, w, 20.0), 13.5, 400, c.text);
            self.ui.text(sub, rect(q.x, q.y + 29.0, w, 18.0), 12.0, 400, if warn { c.warn } else { c.faint });
        }
        Some(r)
    }
    /// What to say about an island on the screen the settings are on: nothing, or that it has no room there.
    fn room(&mut self, i: Island) -> &'static str {
        let ui = &self.ui;
        self.warn = self.lost.get_or_insert_with(|| crate::layout::no_room(ui.st, ui.p.shared(), ui.ctx)).contains(&i);
        if self.warn {
            tr("Not enough room on this screen")
        } else {
            ""
        }
    }
    fn toggle(&mut self, title: &str, sub: &str, on: bool, f: fn(&mut Config)) {
        self.switch(title, sub, on, Act::Set(Rc::new(f)));
    }
    fn switch(&mut self, title: &str, sub: &str, on: bool, act: Act) {
        if let Some(r) = self.card(title, sub, 44.0) {
            self.ui.toggle(r, ROW_PAD, ROW_RADIUS, on, title, act);
        }
    }
    fn pick(&mut self, title: &str, sub: &str, items: &[Pick]) {
        self.choose(title, sub, &items.iter().map(|(l, on, f)| (l.to_string(), *on, Act::Set(f.clone()))).collect::<Vec<_>>());
    }
    fn choose(&mut self, title: &str, sub: &str, items: &[(String, bool, Act)]) {
        let translated: Vec<_> = items.iter().map(|(name, on, act)| (vi(name).to_owned(), *on, act.clone())).collect();
        let items = translated.as_slice();
        let w = items.iter().map(|i| self.ui.p.measure(&i.0, 12.5, 600)).fold(0.0, f32::max) + 26.0;
        let w = (w * items.len() as f32).min((self.a.w - 2.0 * ROW_PAD) * 0.62);
        let Some(q) = self.row(title, sub, w) else { return };
        let r = rect(q.right() - w, q.cy() - 17.0, w, 34.0);
        let from = self.ui.out.spots.len();
        self.ui.segments(r, items);
        // Whoever cannot see the row hears which one it is.
        self.ui.out.spots[from..].iter_mut().for_each(|s| s.detail = title.into());
    }
    /// A choice among many, which opens as a menu under the pointer.
    fn select(&mut self, title: &str, sub: &str, label: &str, widest: f32, menu: Menu) {
        let w = (widest + 68.0).min((self.a.w - 2.0 * ROW_PAD) * 0.5);
        let Some(q) = self.row(title, sub, w) else { return };
        let r = rect(q.right() - w, q.cy() - 16.0, w, 32.0);
        self.ui.p.icon(g::DOWN, rect(r.right() - 30.0, r.y, 20.0, r.h), 12.0, self.ui.c.dim);
        self.ui.button(r.inset(0.0, 0.0), None, label, Kind::Normal, Act::Open(What::Menu(menu))).detail = title.into();
    }
    /// A slider with the number it stands for.
    fn amount(&mut self, title: &str, label: &str, at: f32, slide: Slide) {
        let Some(q) = self.row(title, "", 250.0) else { return };
        self.ui.slider(rect(q.right() - 198.0, q.cy() - 14.0, 132.0, 28.0), at, None, title, slide);
        let color = self.ui.c.text;
        self.ui.right(label, rect(q.right() - 58.0, q.y, 58.0, q.h), 12.5, 400, color);
    }
    fn button(&mut self, title: &str, sub: &str, label: &str, act: Act) {
        let label = vi(label);
        let w = self.ui.p.measure(label, 13.0, 600) + 32.0;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.button(rect(q.right() - w, q.cy() - 16.0, w, 32.0), None, label, Kind::Normal, act).detail =
                [title, sub].iter().filter(|s| !s.is_empty()).map(|s| s.to_string()).collect::<Vec<_>>().join(", ");
        }
    }
    fn field(&mut self, title: &str, sub: &str, f: Field, hint: &str) {
        let w = (self.a.w - 2.0 * ROW_PAD) * 0.36;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.field(rect(q.right() - w, q.cy() - 17.0, w, 34.0), f, hint, None, 13.0);
            if let Some(s) = self.ui.out.spots.last_mut() {
                s.detail = title.into();
            }
        }
    }
    fn note(&mut self, s: &str) {
        let s = vi(s);
        if self.find.is_some() {
            return;
        }
        let w = self.a.w - 8.0;
        let h = self.ui.p.shared().measure(s, 12.5, 400, Some(w)).1;
        let r = self.a.cut_top(h + 12.0);
        if !self.dry {
            self.ui.para(s, rect(r.x + 4.0, r.y + 4.0, w, h), 12.5, self.ui.c.dim);
        }
    }
}

macro_rules! picks {
    ($cur:expr, $a:ident . $b:ident; $($label:expr => $val:expr),+ $(,)?) => {
        &[$(($label, $cur == $val, Rc::new(|c: &mut Config| c.$a.$b = $val) as Change)),+]
    };
}

/// A way to show the date is called what it looks like today.
pub fn date_name(st: &State, d: DateShows) -> String {
    if d == DateShows::Off {
        tr("Off").into()
    } else {
        st.bar_date(d)
    }
}
pub fn island_name(i: Island) -> &'static str {
    match i {
        Island::Status => tr("Clock and status"),
        Island::Tray => tr("Tray icons"),
        Island::Pill => tr("Pill"),
        Island::Apps => tr("Apps"),
        Island::Memory => tr("Memory"),
        Island::Cpu => tr("Processor"),
        Island::Disk => tr("Disks"),
        Island::Network => tr("Network"),
        Island::Ai => tr("AI limits"),
        Island::Github => "GitHub",
        Island::ScreenTime => tr("Screen time"),
        Island::Wallpaper => tr("Wallpaper"),
        Island::Pet => tr("Pet"),
        Island::ShowDesktop => tr("Show desktop"),
    }
}

fn rows(l: &mut List, p: Page) {
    match p {
        Page::General => general(l),
        Page::Look => look(l),
        Page::Bar => bar(l),
        Page::Pet => pet_page(l),
        Page::Cursor => cursor_page(l),
        Page::Islands => islands(l),
        Page::Apps => apps(l),
        Page::Home => home(l),
        Page::Quick => quick(l),
        Page::Search => search(l),
        Page::Alerts => alerts(l),
        Page::Keys => keys(l),
        Page::Ai => ai(l),
        Page::Feeds => feeds(l),
        Page::Privacy => privacy(l),
        Page::Guide => guide::body(l),
        Page::About => about(l),
    }
}

fn general(l: &mut List) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    l.section(tr("Basics"));
    let vi = smooth_core::i18n::language_code() == "vi";
    l.switch("Tiếng Việt", "English  /  Tiếng Việt", vi, Act::Set(Rc::new(move |c| c.general.language = if vi { "en" } else { "vi" }.to_owned())));
    let all = smooth_core::i18n::locales();
    let label = smooth_core::i18n::find(&cfg.general.language).map_or(tr("Auto"), |l| l.name());
    let widest = all.iter().map(|l| l.name()).chain([tr("Auto")]).map(|n| l.ui.p.measure(n, 13.0, 600)).fold(0.0, f32::max);
    l.select(tr("Language"), "", label, widest, Menu::Language);
    l.field(tr("What to call you"), "", Field::Name, st.user.split(' ').next().unwrap_or(""));
    let size = st.size.unwrap_or(cfg.general.size);
    l.amount(tr("Size"), &format!("{size}%"), (size - General::SIZE_MIN) / (General::SIZE_MAX - General::SIZE_MIN), Slide::Size);
    l.pick(tr("Clock"), "", picks!(cfg.general.clock, general.clock; tr("Automatic") => Clock::Auto, tr("24 h") => Clock::H24, tr("12 h") => Clock::H12));
    l.toggle(tr("Week starts on Monday"), "", cfg.general.week_starts_monday, |c| c.general.week_starts_monday ^= true);
    switch(l, "Adaptive Performance", "60 FPS on interaction · reduce when idle, on battery or gaming", "adaptive", true);
    l.section("Windows");
    if !st.installed {
        l.button(tr("Install Smooth"), tr("Copies it to your programs and adds it to Start and to Installed apps"), tr("Install"), Act::Install);
    }
    let mode = st.cfg.studio.get("startup_mode", if st.autostart && crate::install::scheduled() { 1 } else { 0 });
    l.choose(
        if smooth_core::i18n::language_code() == "vi" { "Chế độ khởi động" } else { "Startup Mode" },
        if st.startup_busy {
            if smooth_core::i18n::language_code() == "vi" {
                "Đang áp dụng…"
            } else {
                "Applying…"
            }
        } else {
            ""
        },
        &[
            (crate::local::label("Normal").into(), mode == 0, Act::StartupMode(0)),
            (crate::local::label("Fast Startup").into(), mode == 1, Act::StartupMode(1)),
            (crate::local::label("Priority Startup").into(), mode == 2, Act::StartupMode(2)),
        ],
    );
    l.switch(tr("Start with Windows"), "", st.autostart, Act::Autostart(!st.autostart));
    l.toggle(tr("Replace the taskbar"), tr("The Windows taskbar hides while this runs"), cfg.general.replace_taskbar, |c| c.general.replace_taskbar ^= true);
    l.toggle(tr("Step aside for games"), tr("Hides the bar in full-screen games. Win and Alt+Tab follow your shortcut settings"), cfg.games.step_aside, |c| c.games.step_aside ^= true);
}

fn look(l: &mut List) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    l.section(tr("Glass"));
    l.pick(tr("Theme"), "", picks!(cfg.look.theme, look.theme; tr("Dark") => Theme::Dark, tr("Light") => Theme::Light, tr("Like Windows") => Theme::Auto));
    l.pick(
        tr("Background"),
        tr("Live blurs what is behind; wallpaper costs less"),
        picks!(cfg.look.glass, look.glass; tr("Live") => Glass::Live, tr("Wallpaper") => Glass::Wallpaper, tr("Solid") => Glass::Solid),
    );
    if let Some(q) = l.row(tr("Tint"), tr("How strongly the glass is coloured"), 230.0) {
        let r = rect(q.right() - 220.0, q.cy() - 15.0, 220.0, 30.0);
        l.ui.slider(r, (cfg.look.tint - 0.3) / 0.65, None, tr("Tint"), Slide::Tint);
    }
    accent(l);
    l.field(tr("Typeface"), tr("Name of an installed font; empty for the system one"), Field::Font, "Segoe UI");
    l.section(tr("Motion"));
    l.pick(tr("Character"), "", picks!(cfg.look.style, look.style; tr("Springy") => MotionStyle::Springy, tr("Calm") => MotionStyle::Calm));
    l.pick(tr("Speed"), "", picks!(cfg.look.speed, look.speed; tr("Relaxed") => MotionSpeed::Relaxed, tr("Normal") => MotionSpeed::Normal, tr("Snappy") => MotionSpeed::Snappy));
    l.toggle(tr("Scroll long titles"), "", cfg.look.marquee, |c| c.look.marquee ^= true);
    l.toggle(tr("Colour from the album cover"), "", cfg.look.album_colour, |c| c.look.album_colour ^= true);
    if !st.look.animations {
        l.note(tr("Animation effects are switched off in Windows, so everything appears at once here too."));
    }
}

/// The choice of the screen that the rest of the page is about, if it is one alone. What is looked for is found among the
/// settings for all of them.
fn only(l: &mut List) -> Option<String> {
    let st = l.ui.st;
    if st.choice().is_empty() {
        return None;
    }
    let widest = st.choice().iter().map(|d| d.name.as_str()).chain([tr("All screens")]).map(|n| l.ui.p.measure(n, 13.0, 600)).fold(0.0, f32::max);
    l.select(tr("Settings for"), "", st.only().map_or(tr("All screens"), |d| &d.name), widest, Menu::Screens);
    st.only().filter(|_| l.find.is_none()).map(|d| d.key.clone())
}
/// Whether that screen has a bar. Returns what it is now.
fn has_bar(l: &mut List, key: &str) -> bool {
    let st = l.ui.st;
    let all: Vec<String> = st.displays.iter().map(|d| d.key.clone()).collect();
    let bars = st.cfg.bar.bars(&all.iter().map(|k| k.as_str()).collect::<Vec<_>>());
    let on = bars.iter().any(|n| all[*n] == key);
    let screen = key.to_owned();
    let toggle = Act::Set(Rc::new(move |c| c.bar.toggle_screen(&screen, &all.iter().map(|k| k.as_str()).collect::<Vec<_>>())));
    l.switch(tr("Bar on this screen"), if on && bars.len() == 1 { tr("One screen always keeps its bar") } else { "" }, on, toggle);
    on
}
fn hiding(l: &mut List, now: Hide, set: impl Fn(Hide) -> Change) {
    let items = [(tr("Never"), Hide::Never), (tr("When in the way"), Hide::Covered), (tr("Always"), Hide::Always)];
    l.pick(tr("Hide by itself"), tr("Touch the screen edge to bring it back"), &items.map(|(name, h)| (name, now == h, set(h))));
}
fn hiding_note(l: &mut List, now: Hide) {
    match now {
        Hide::Never => {}
        Hide::Covered => l.note(tr("The bar leaves while a window reaches it. The pill still comes out for notifications, codes and the volume.")),
        Hide::Always => l.note(tr("The pill still comes out for notifications, codes and the volume.")),
    }
}

fn bar(l: &mut List) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    if let Some(key) = only(l) {
        if has_bar(l, &key) {
            let (now, all) = (cfg.bar.hide_on(&key), cfg.bar.hide);
            // What is like on the other screens goes on following them.
            hiding(l, now, |h| {
                let key = key.clone();
                Rc::new(move |c: &mut Config| c.bar.on_screen(&key, |s| s.hide = (h != all).then_some(h)))
            });
            hiding_note(l, now);
        }
        return;
    }
    l.section("Bar · Glass & colour");
    if l.wanted("Bar preview", "") {
        let r = l.a.cut_top(68.).inset(0., 4.);
        if !l.dry {
            let ui = &mut l.ui;
            let col = crate::surface::bar_palette(ui.st);
            let rgb = smooth_core::color::rgb;
            ui.p.fill_gradient(r, 14., &[(0., rgb(0x1e3551)), (0.37, rgb(0x81acc4)), (0.7, rgb(0xb998a2)), (1., rgb(0x45395d))], true);
            let b = r.center(260f32.min(r.w - 20.), 42.);
            ui.p.fill_gradient(b, 21., &[(0., col.tint.0), (1., col.tint.1)], false);
            ui.p.stroke(b, 21., 1., col.rim);
            super::bar::finish(ui, b);
            ui.p.icon(g::PLAY, rect(b.x + 10., b.y, 34., b.h), 14., col.text);
            ui.center("Smooth", b, 14., 620, col.text);
            for (i, h) in [6., 14., 20., 9., 16., 6.].iter().enumerate() {
                ui.p.fill(rect(b.right() - 45. + 5. * i as f32, b.cy() - h * 0.5, 3., *h), 1.5, col.text);
            }
        }
    }
    options(l, "Dynamic Themes", "theme_mode", 0, &["Manual", "Wallpaper", "Time", "App"]);
    options(l, "Finish", "finish", 0, &["Classic", "Glass", "Liquid", "Solid", "Prism"]);
    if let Some(q) = l.row("Colour", "", 354.) {
        let ui = &mut l.ui;
        let s = &ui.st.cfg.studio;
        let names = ["Auto", "Ink", "Ocean", "Plum", "Jade", "Rose", "Ember", "Iris", "Sage", "Pearl"];
        let now = if smooth_core::color::Color::parse(s.line("hex")).is_some() { -1 } else { s.get("tint", 0) };
        let width = 350f32.min(q.w - 70.);
        for (i, r) in rect(q.right() - width, q.y, width, q.h).columns(10, 2.).into_iter().enumerate() {
            let col = if i == 0 { ui.c.solid } else { smooth_core::color::rgb(crate::surface::SWATCHES[i]) };
            let b = r.center(26., 26.);
            let on = i as i32 == now;
            let white = smooth_core::color::Color::WHITE;
            ui.p.fill_gradient(b, 13., &[(0., col.mix(white, 0.32)), (1., col)], false);
            ui.p.stroke(b, 13., 1., white.alpha(0.35));
            if on {
                ui.p.stroke(r.center(30., 30.), 15., 1.6, ui.c.accent);
            }
            if i == 0 || on {
                ui.p.icon(
                    if on { g::CHECK } else { g::BRUSH },
                    b,
                    12.,
                    if i == 0 {
                        ui.c.text
                    } else if i == 9 {
                        smooth_core::color::Color::BLACK
                    } else {
                        white
                    },
                );
            }
            let spot = ui.spot(r, names[i], 13., Act::TintBar(i as i32));
            spot.role = Role::Radio(on);
            spot.tip = Some(names[i].into());
        }
    }
    l.field("Custom colour", "Pick a preset to clear this value", Field::Studio("hex"), "#243456");
    amount(l, "Opacity (%)", "opacity", 72, 5, 100);
    amount(l, "Highlights (%)", "shine", 65, 0, 100);
    switch(l, "Close all apps", "Wind button beside app icons", "sweep", true);
    l.section(tr("Position"));
    l.pick(tr("Place on the screen"), "", picks!(cfg.bar.edge, bar.edge; tr("Bottom") => Edge::Bottom, tr("Top") => Edge::Top));
    l.amount(tr("Distance from the edge"), &format!("{} px", cfg.bar.distance as u32), cfg.bar.distance / Bar::DISTANCE_MAX, Slide::Distance);
    l.toggle(tr("On every screen"), "", cfg.bar.all_screens, |c| c.bar.all_screens ^= true);
    if cfg.bar.all_screens {
        l.pick(
            tr("Open apps"),
            tr("On the bar of each screen"),
            picks!(cfg.bar.apps_on, bar.apps_on; tr("All") => AppsOn::Everywhere, tr("All on main") => AppsOn::MainAndOwn, tr("Only its own") => AppsOn::Own),
        );
    }
    hiding(l, cfg.bar.hide, |h| Rc::new(move |c: &mut Config| c.bar.hide = h));
    if cfg.bar.hide == Hide::Never {
        l.toggle(tr("Keep space for the bar"), tr("Maximised windows end above it"), cfg.bar.reserve_space, |c| c.bar.reserve_space ^= true);
    }
    hiding_note(l, cfg.bar.hide);
    if cfg.bar.hide != Hide::Never || st.choice().iter().any(|d| cfg.bar.hide_on(&d.key) != Hide::Never) {
        l.toggle(tr("Thin line while hidden"), tr("Shows where the bar comes out, and turns amber when a program wants you"), cfg.bar.line, |c| c.bar.line ^= true);
    }
    l.section(tr("Layout"));
    let layout = |to: Layout| -> Change { Rc::new(move |c: &mut Config| c.bar.arrange(to)) };
    let now = cfg.bar.layout();
    l.pick(tr("Islands"), "", &[(tr("Middle"), Layout::Middle), (tr("As in Windows"), Layout::Windows)].map(|(name, to)| (name, now == Some(to), layout(to))));
    l.pick(
        tr("Background behind the bar"),
        tr("One strip of glass from side to side"),
        picks!(cfg.bar.backing, bar.backing; tr("Off") => Backing::Off, tr("When maximised") => Backing::Filled, tr("Always") => Backing::Always),
    );
    l.toggle(tr("Lock the layout"), tr("Islands and apps stay where they are"), cfg.bar.locked, |c| c.bar.locked ^= true);
    l.button(tr("Reset the layout"), tr("The islands you see at the start come back to their places"), tr("Reset"), Act::Set(Rc::new(|c| c.bar.reset_layout())));
    l.toggle(tr("Floating panels"), tr("Open panels without moving the icons on the bar"), cfg.bar.floating_panels, |c| c.bar.floating_panels ^= true);
}

fn islands(l: &mut List) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    if let Some(key) = only(l) {
        if !has_bar(l, &key) {
            return;
        }
        l.section(tr("On the bar of this screen"));
        for i in cfg.bar.islands().filter(|i| *i != Island::Pet && *i != Island::Pill && (*i != Island::Tray || !cfg.bar.tray_pins.is_empty())) {
            let (on, key) = (cfg.bar.is_on(i, &key), key.clone());
            let act = Act::Set(Rc::new(move |c: &mut Config| {
                c.bar.on_screen(&key, |s| {
                    s.without.retain(|x| *x != i);
                    s.without.extend(on.then_some(i));
                })
            }));
            let here = st.only().is_some_and(|d| d.monitor == l.ui.ctx.monitor);
            let sub = if here { l.room(i) } else { "" };
            l.switch(island_name(i), sub, on, act);
        }
        return;
    }
    l.section("Pill · Dynamic Island");
    switch(l, "Live Activities", "Downloads, builds, archives and installers", "live", true);
    options(l, "Display", "pill", 0, &["Auto", "Text", "Tasks", "Music"]);
    options(l, "Click", "action", 4, &["Home", "Apps", "Quick", "Start", "Hub"]);
    switch(l, "Adaptive activity", "Show the active app instead of idle text in Auto", "active_app", false);
    switch(l, "Smart shortcut", "Show a shortcut for alerts or unfinished tasks", "smart", true);
    switch(l, "Hide titles", "Use app names in the Pill and Hub", "private", false);
    l.note("Middle-click the Pill for the Hub. Right-click for windows.");
    switch(l, "Second activity", "Show a second action beside music, timers and the greeting", "secondary", true);
    l.note(crate::local::label("Shift + wheel on the Pill · 1–6 or Ctrl + Tab in the Hub"));
    switch(l, "Controls", "Hub, mute and playback", "controls", true);
    switch(l, "Song progress", "Drag under the title to seek when supported", "timeline", true);
    switch(l, "Use task count", "Show the number of open windows", "count", false);
    l.note("{name}  ·  {time}  ·  {apps}  ·  {volume}  ·  {title}  ·  {artist}");
    for (key, label) in [
        ("morning", "Morning · 05–11"),
        ("day", "Afternoon · 12–17"),
        ("evening", "Evening · 18–22"),
        ("night", "Night · 23–04"),
        ("busy", "5+ windows"),
        ("silent", "Muted"),
        ("music", "Now playing"),
    ] {
        l.field(label, "", Field::Studio(key), if key == "music" { "{title}" } else { "Automatic" });
    }
    l.section(tr("On the bar"));
    if !cfg.bar.locked {
        l.note(tr("Drag islands along the bar to arrange them."));
    }
    for i in Island::ALL.iter().copied().filter(|i| *i != Island::Pet) {
        let now = cfg.bar.zone(i);
        let places = [(tr("Off"), None), (tr("Left"), Some(Zone::Left)), (tr("Middle"), Some(Zone::Middle)), (tr("Right"), Some(Zone::Right))];
        // The tray is there as soon as something is pinned to it.
        let places = places.iter().filter(|p| p.1.is_some() || !i.fixed() && i != Island::Tray);
        let places: Vec<_> = places
            .map(|(name, z)| {
                (*name, now == *z, {
                    let z = *z;
                    Rc::new(move |c: &mut Config| c.bar.put(i, z)) as Change
                })
            })
            .collect();
        match i {
            Island::Tray if cfg.bar.tray_pins.is_empty() => {}
            _ => {
                let sub = l.room(i);
                l.pick(island_name(i), sub, &places)
            }
        }
        if i == Island::Disk && now.is_some() {
            l.pick(tr("On the disk island"), "", picks!(cfg.bar.disk, bar.disk; tr("Free space") => DiskShows::Free, tr("Activity") => DiskShows::Activity));
        }
    }
    l.button(tr("Tray icons"), "", tr("Choose"), Act::Open(What::Quick(Quick::Tray)));
    l.section(island_name(Island::Status));
    let symbol = |l: &mut List, name: &str, s: Symbol| {
        let on = cfg.status.shows(s);
        l.switch(name, "", on, Act::Set(Rc::new(move |c| c.status.show(s, !on))));
    };
    let clock = cfg.status.shows(Symbol::Clock);
    symbol(l, tr("Clock"), Symbol::Clock);
    if clock {
        l.toggle(tr("Show seconds"), "", cfg.status.seconds, |c| c.status.seconds ^= true);
    }
    let widest = DateShows::ALL.iter().map(|d| l.ui.p.measure(&date_name(st, *d), 13.0, 600)).fold(0.0, f32::max);
    l.select(tr("Date"), "", &date_name(st, cfg.status.date), widest, Menu::Date);
    if clock && cfg.status.date != DateShows::Off {
        l.toggle(tr("Date below the time"), "", cfg.status.two_lines, |c| c.status.two_lines ^= true);
    }
    if cfg.weather.town.is_some() {
        symbol(l, tr("Weather"), Symbol::Weather);
    }
    symbol(l, tr("Network"), Symbol::Network);
    symbol(l, tr("Sound"), Symbol::Sound);
    if st.battery.is_some() {
        symbol(l, tr("Battery"), Symbol::Battery);
        if cfg.status.shows(Symbol::Battery) {
            l.pick(
                tr("Battery percentage"),
                &tr("Low is {} or less").replace("{}", &percent(Status::LOW)),
                picks!(cfg.status.battery_percent, status.battery_percent; tr("Always") => Percentage::Always, tr("When low") => Percentage::Low, tr("Never") => Percentage::Never),
            );
        }
    }
    if st.net.bluetooth.is_some() {
        l.toggle(tr("Batteries of devices"), tr("A small ring for each one that is connected over Bluetooth"), cfg.status.devices, |c| c.status.devices ^= true);
    }
    if !super::bar::opens_quick(st) {
        l.note(tr("Right-click the bar to open the quick settings."));
    }
    symbol(l, tr("Microphone in use"), Symbol::Microphone);
    symbol(l, tr("Camera in use"), Symbol::Camera);
    l.pick(
        tr("Keyboard language"),
        tr("Automatic: when there is more than one"),
        picks!(cfg.status.keyboard, status.keyboard; tr("Automatic") => Shows::Auto, tr("Always") => Shows::Always, tr("Never") => Shows::Never),
    );
    if cfg.status.keyboard != Shows::Never {
        l.toggle(tr("Name it in the pill"), tr("For a moment, when the language changes"), cfg.status.keyboard_pill, |c| c.status.keyboard_pill ^= true);
    }
}

fn apps(l: &mut List) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    l.section("Smart Window Manager");
    options(l, "Layout", "layout", 0, &["Halves", "Thirds", "Grid", "Focus"]);
    switch(l, "Snap zones", "Hold Shift while dragging a window by its title bar", "snap", false);
    l.button("Arrange windows", "Tile visible windows on this screen", "Arrange", Act::Layout(0));
    l.button("Save layout", "Keep positions on this screen", "Save", Act::Layout(1));
    l.button("Restore layout", "Match windows of running apps", "Restore", Act::Layout(2));
    l.section(tr("On the bar"));
    l.toggle(tr("Middle-click to close an app"), tr("Closes all its windows instead of opening a new one"), cfg.bar.middle_click_closes, |c| c.bar.middle_click_closes ^= true);
    let size = cfg.bar.icon_size;
    l.amount(tr("App icon size"), &format!("{} px", size as u32), (size - Bar::ICON_SIZE_MIN) / (Bar::ICON_SIZE_MAX - Bar::ICON_SIZE_MIN), Slide::IconSize);
    l.toggle(tr("Magnify icons"), "", cfg.bar.magnify, |c| c.bar.magnify ^= true);
    l.toggle(tr("Show names while pointing"), "", cfg.bar.labels, |c| c.bar.labels ^= true);
    l.toggle(tr("Peek at windows"), tr("Shows a window whole while pointing at its preview"), cfg.bar.peek, |c| c.bar.peek ^= true);
    for id in &cfg.bar.hidden_apps {
        let k = id.clone();
        l.button(&st.app_name(id), tr("Hidden from the bar"), tr("Show again"), Act::Set(Rc::new(move |c| c.bar.hidden_apps.retain(|x| *x != k))));
    }
    // Those that were chosen stay in the list while they are closed, or they could not be switched off.
    let closed = cfg.bar.always_show.iter().filter(|id| !st.left_out.iter().any(|a| a.0 == **id)).map(|id| (id, None));
    let apps: Vec<_> = st.left_out.iter().map(|(id, why)| (id, Some(*why))).chain(closed).collect();
    if !apps.is_empty() {
        l.section(tr("Always show"));
        l.note(tr("Windows of these apps stay out of the bar and Alt+Tab, as in Windows. Switch on the ones you miss."));
    }
    for (id, why) in apps {
        let (k, on) = (id.clone(), cfg.bar.always_show.contains(id));
        let sub = match why {
            Some(Aside::Asked) => tr("Asks to be left out"),
            Some(Aside::ClickThrough) => tr("Lets clicks through"),
            None => "",
        };
        l.switch(&st.app_name(id), sub, on, Act::Set(Rc::new(move |c| if on { c.bar.always_show.retain(|x| *x != k) } else { c.bar.always_show.push(k.clone()) })));
    }
}

fn home(l: &mut List) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    l.section(tr("What the pill opens"));
    l.toggle(tr("Music"), "", cfg.home.media, |c| c.home.media ^= true);
    l.toggle(tr("Timer and focus"), "", cfg.home.timer, |c| c.home.timer ^= true);
    l.toggle(tr("Stash"), tr("Remembers what you copied"), cfg.home.stash, |c| c.home.stash ^= true);
    l.toggle(tr("To do"), "", cfg.home.todo, |c| c.home.todo ^= true);
    l.toggle(tr("Notifications"), "", cfg.home.notifications, |c| c.home.notifications ^= true);
    l.toggle(tr("Calendar"), "", cfg.home.calendar, |c| c.home.calendar ^= true);
    l.section(tr("Music"));
    l.toggle(tr("Show new songs in the pill"), tr("For a moment, also while it shows something else"), cfg.home.new_songs, |c| c.home.new_songs ^= true);
    l.section(tr("Focus"));
    l.pick(tr("Length"), "", picks!(cfg.home.focus_minutes, home.focus_minutes; "15" => 15, "25" => 25, "45" => 45, "60" => 60, "90" => 90));
}

fn quick(l: &mut List) {
    let st = l.ui.st;
    let there = |t: &Tile, wide| t.wide() == wide && super::quick::useful(st, *t);
    for (wide, title) in [(true, tr("Wide tiles")), (false, tr("Small tiles"))] {
        l.section(title);
        let shown: Vec<Tile> = st.cfg.quick.tiles.iter().copied().filter(|t| there(t, wide)).collect();
        for (i, t) in shown.iter().enumerate() {
            tile(l, *t, Some((i > 0, i + 1 < shown.len())));
        }
        for t in Tile::ALL.iter().filter(|t| there(t, wide) && !shown.contains(t)) {
            tile(l, *t, None);
        }
    }
    l.section(tr("Sliders"));
    l.toggle(tr("Show percentages"), "", st.cfg.quick.percent, |c| c.quick.percent ^= true);
    l.toggle(tr("One brightness slider for all screens"), "", st.cfg.quick.all_screens, |c| c.quick.all_screens ^= true);
    l.toggle(tr("Sound after changing the volume"), "", st.cfg.quick.chime, |c| c.quick.chime ^= true);
}

/// `places`: whether there is another one before and after it, if it is shown.
fn tile(l: &mut List, t: Tile, places: Option<(bool, bool)>) {
    let name = super::quick::tile(t).1;
    let detail = if t == Tile::DarkMode { tr("Of Windows and the apps") } else { "" };
    let Some(r) = l.card(name, detail, 120.0) else { return };
    l.ui.toggle(r, ROW_PAD, ROW_RADIUS, places.is_some(), name, Act::Set(Rc::new(move |c| c.quick.toggle(t))));
    let Some((before, after)) = places else { return };
    let mut a = rect(r.right() - ROW_PAD - 122.0, r.cy() - 16.0, 68.0, 32.0);
    for (there, back, glyph, label) in [(before, true, g::UP, tr("Move up")), (after, false, g::DOWN, tr("Move down"))] {
        let b = a.cut_left(34.0).center(32.0, 32.0);
        if there {
            l.ui.icon_button(b, glyph, label, Act::Set(Rc::new(move |c| c.quick.step(t, back)))).detail = name.into();
        }
    }
}

fn search(l: &mut List) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    l.section(tr("Search"));
    l.pick(tr("Search the web with"), "", picks!(cfg.search.engine, search.engine; "Google" => Engine::Google, "DuckDuckGo" => Engine::DuckDuckGo, "Bing" => Engine::Bing, "Brave" => Engine::Brave));
    l.toggle(tr("Find files"), tr("Uses the index Windows already keeps"), cfg.search.files, |c| c.search.files ^= true);
    l.section(tr("Start"));
    l.toggle(tr("Show recent files"), "", cfg.search.recent, |c| c.search.recent ^= true);
    l.toggle(tr("Show all apps"), tr("Without them only the pinned ones; search still finds everything"), cfg.search.all_apps, |c| c.search.all_apps ^= true);
    l.section(tr("Good to know"));
    l.note(tr("Type a sum to calculate it, “timer 10” to start a timer, “yt”, “gh”, “wiki” or “maps” and a few words to search there."));
}

fn alerts(l: &mut List) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    l.section(tr("Notifications"));
    l.toggle(tr("Do not disturb"), tr("New ones wait quietly in the home panel"), cfg.alerts.do_not_disturb, |c| c.alerts.do_not_disturb ^= true);
    l.toggle(tr("Show in the pill"), "", cfg.alerts.in_pill, |c| c.alerts.in_pill ^= true);
    l.pick(tr("For how long"), "", picks!(cfg.alerts.seconds, alerts.seconds; tr("4 s") => 4, tr("6 s") => 6, tr("10 s") => 10, tr("20 s") => 20));
    l.toggle(tr("Offer login codes"), tr("A code from a message is one click from the clipboard"), cfg.alerts.codes, |c| c.alerts.codes ^= true);
    l.toggle(tr("Screenshots"), tr("They wait in the pill for a moment, to be dragged where you need them"), cfg.alerts.shots, |c| c.alerts.shots ^= true);
    l.section("T3 Code");
    l.pick(
        tr("Agents"),
        if st.found.t3.is_some() { tr("The pill tells, a click opens the thread") } else { tr("T3 Code is not on this computer") },
        picks!(cfg.alerts.agents, alerts.agents; tr("Off") => Agents::Off, tr("When needed") => Agents::Needed, tr("Also when done") => Agents::All),
    );
    l.section(tr("From other programs"));
    for id in &cfg.alerts.muted {
        let k = id.clone();
        l.button(&st.app_name(id), tr("Muted"), tr("Unmute"), Act::Set(Rc::new(move |c| c.alerts.muted.retain(|x| *x != k))));
    }
    if st.notes_denied {
        l.button(tr("Windows is not sharing notifications"), tr("Allow access in Windows settings"), tr("Open settings"), Act::Url("ms-settings:privacy-notifications".into()));
    }
    l.button(tr("Windows shows its own banners too"), tr("You can switch them off there"), tr("Open settings"), Act::Url("ms-settings:notifications".into()));
}

fn keys(l: &mut List) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    l.section(tr("Taken over from Windows"));
    l.toggle(tr("Windows key"), tr("Start, Win+1–9, Win+A, Win+N, Win+B, Win+S"), cfg.general.win_key, |c| c.general.win_key ^= true);
    l.toggle("Alt+Tab", tr("Live window switcher; type to filter, Del closes"), cfg.general.alt_tab, |c| c.general.alt_tab ^= true);
    let vi=smooth_core::i18n::language_code()=="vi";
    options(l,if vi{"Chế độ Alt+Tab"}else{"Alt+Tab mode"},"switch_mode",0,if vi{&["Cửa sổ","Tất cả tab","Ứng dụng"]}else{&["Windows","All tabs","Apps"]});
    l.note(guide::lang("Hold Alt to load accessible tabs. Apps shows the last window of each app. Tabs that Windows cannot read stay grouped by window.","Giữ Alt để nạp các tab Windows đọc được. Ứng dụng chỉ hiện cửa sổ gần nhất của mỗi app. Các tab không được chia sẻ vẫn gộp theo cửa sổ."));
    l.toggle(tr("Volume keys"), tr("The pill shows the volume instead of the Windows bubble"), cfg.general.media_keys, |c| c.general.media_keys ^= true);
    l.toggle("Win+V", if cfg.feeds.clipboard { tr("What you copied, with pictures and a search") } else { tr("Needs “Remember what I copy”, under Privacy") }, cfg.general.clips_key, |c| {
        c.general.clips_key ^= true
    });
    l.section(tr("All shortcuts"));
    for (k, t) in [
        ("Win", tr("Start and search")),
        ("Win + 1…9", tr("Open or switch to an app on the bar")),
        ("Win + Shift + 1…9", tr("New window of that app")),
        ("Win + A", tr("Quick settings")),
        ("Win + N", tr("Notifications")),
        ("Win + B", tr("Apps in the background")),
        ("Win + V", tr("What you copied")),
        ("Win + Ctrl + V", tr("Sound")),
        ("Alt + Tab", tr("Switch windows")),
        ("Ctrl + ↵", tr("Open a result as administrator")),
        ("Esc", tr("Close")),
    ] {
        if let Some(q) = l.row(t, "", 190.0) {
            let w = l.ui.p.measure(k, 12.5, 600) + 20.0;
            let r = rect(q.right() - w, q.cy() - 13.0, w, 26.0);
            l.ui.p.fill(r, 8.0, l.ui.c.track);
            l.ui.center(k, r, 12.5, 600, l.ui.c.dim);
        }
    }
    l.note(tr("While a window that runs as administrator is in front, Windows keeps these keys to itself."));
}

fn ai(l: &mut List) {
    let vietnamese=smooth_core::i18n::language_code()=="vi";
    let names=if vietnamese {["Vòng kép","Cục pin","Bình lỏng","Mèo canh giờ"]} else {["Dual rings","Battery cells","Liquid glass","Watch cat"]};
    l.section(if vietnamese {"Giao diện"} else {"Appearance"});
    options(l,if vietnamese {"Kiểu hiển thị"} else {"Display style"},"ai_style",0,&names);
    let st = l.ui.st;
    let cfg = &st.cfg;
    l.section(tr("Where the numbers come from"));
    match st.found.t3 {
        Some(n) => {
            let sub = format!("{} {}", tr("Found:"), plural(n as u64, "account with limits", "accounts with limits"));
            l.toggle("T3 Code", &sub, cfg.ai.t3, |c| c.ai.t3 ^= true)
        }
        None => {
            l.row("T3 Code", tr("Not on this PC. It knows the limits of all accounts you use in it"), 0.0);
        }
    }
    let (now, sub) = match (cfg.ai.claude, st.claude_ready, st.found.claude) {
        (true, true, _) => (Claude::Code, tr("Connected: limits update while you use it")),
        (true, _, true) => (Claude::App, tr("Claude Code also tells when limits start over")),
        (false, _, true) => (Claude::Off, tr("Nothing is read")),
        _ => (Claude::Off, tr("Reads your limits from Claude Code, never your account")),
    };
    let mut ways = vec![(tr("Off"), Claude::Off), (tr("App"), Claude::App), ("Claude Code", Claude::Code)];
    ways.retain(|w| w.1 != Claude::App || st.found.claude);
    l.choose("Claude", sub, &ways.into_iter().map(|(n, c)| (n.to_string(), now == c, Act::Claude(c))).collect::<Vec<_>>());
    l.toggle("Codex", tr("Reads what it writes down on this PC"), cfg.ai.codex, |c| c.ai.codex ^= true);
    for (i, s) in cfg.ai.sources.iter().enumerate() {
        let name = if s.starts_with("https://") { short_url(s) } else { smooth_platform::util::file_stem(s) };
        let sub = match st.found.own.get(i) {
            Some(0) => tr("No limits in there").to_string(),
            Some(n) => plural(*n as u64, "account with limits", "accounts with limits"),
            None => String::new(),
        };
        let gone = s.clone();
        l.button(&name, &sub, tr("Remove"), Act::Set(Rc::new(move |c| c.ai.sources.retain(|x| *x != gone))));
    }
    l.field(tr("Something else"), tr("A JSON file or an https:// address"), Field::Limits, "C:\\…\\limits.json");
    l.button(tr("Example of such a file"), tr("Any program or script can write one"), tr("Copy"), Act::Copy(EXAMPLE.into()));
    if !st.accounts.is_empty() {
        l.section(tr("Accounts"));
        for (p, seat) in st.accounts.iter().zip(seats(&cfg.ai, &st.accounts)) {
            let used = p.main(cfg.ai.number, utc(st)).map_or(String::new(), |w| limit(&cfg.ai, w.used));
            let sub = if p.maker == p.name { used } else { format!("{}, {used}", p.maker) };
            let to = |s: Seat| -> Change {
                let id = p.id.clone();
                Rc::new(move |c: &mut Config| {
                    c.ai.accounts.insert(id.clone(), s);
                })
            };
            l.pick(&p.name, &sub, &[(tr("On the bar"), Seat::Bar), (tr("In the panel"), Seat::Panel), (tr("Hidden"), Seat::Hidden)].map(|(n, s)| (n, seat == s, to(s))));
        }
    }
    l.section(tr("On the bar"));
    l.pick(
        tr("How much to show"),
        tr("A click always shows everything"),
        picks!(cfg.ai.detail, ai.detail; tr("Only rings") => Detail::Rings, tr("Numbers") => Detail::Numbers, tr("Names too") => Detail::Names),
    );
    l.note(guide::lang("Only rings · Outside: day or session. Inside: week. White means full, gold half, red low. A dim track means unavailable.","Chỉ vòng · Ngoài là ngày hoặc phiên, trong là tuần. Trắng khi đầy, vàng khi còn nửa, đỏ khi gần hết. Vòng mờ khi thiếu dữ liệu."));
    if cfg.ai.detail!=Detail::Rings { l.pick(tr("Numbers and rings show"), "", picks!(cfg.ai.count, ai.count; tr("What is left") => Count::Left, tr("What is used") => Count::Used));
    l.pick(tr("Which limit"), "", picks!(cfg.ai.number, ai.number; tr("The most used") => Number::Fullest, tr("Session") => Number::Session, tr("Week") => Number::Week)); }
    let on = cfg.bar.zone(Island::Ai).is_some();
    let sub = l.room(Island::Ai);
    l.switch(tr("Show this island"), sub, on, Act::Set(Rc::new(move |c| c.bar.put(Island::Ai, (!on).then_some(Zone::Middle)))));
    l.section(tr("Notifications"));
    l.toggle(tr("Tell me about my limits"), tr("When one is nearly used up, and when it is back"), cfg.ai.warn, |c| c.ai.warn ^= true);
}

fn feeds(l: &mut List) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    l.section(tr("Weather"));
    match &cfg.weather.town {
        Some(t) => l.button(&t.name, &t.region, tr("Remove"), Act::Set(Rc::new(|c| c.weather.town = None))),
        None => {
            l.field(tr("Town"), tr("Weather comes from Open-Meteo once you choose one"), Field::Town, tr("Search for a town"));
            for t in st.towns.iter().take(6) {
                l.button(&t.name, &t.region, tr("Choose"), Act::Town(t.clone()));
            }
        }
    }
    l.pick(tr("Units"), "", picks!(cfg.weather.units, weather.units; "°C" => Units::Celsius, "°F" => Units::Fahrenheit));
    l.section(tr("Calendars"));
    for (i, u) in cfg.feeds.calendars.iter().enumerate() {
        l.button(
            &short_url(u),
            tr("Refreshes every half hour"),
            tr("Remove"),
            Act::Set(Rc::new(move |c| {
                if i < c.feeds.calendars.len() {
                    c.feeds.calendars.remove(i);
                }
            })),
        );
    }
    l.field(tr("Add a calendar"), tr("Private .ics address from Google, Outlook or Apple"), Field::Calendar, "https://…");
    l.section(tr("Accounts"));
    l.field("GitHub", tr("Shows public contributions of this user"), Field::Github, tr("User name"));
}

fn privacy(l: &mut List) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    l.section(tr("What stays here"));
    l.note(tr("There is no account and no tracking. Notes, clipboard and screen time live in one folder on this PC and are never sent anywhere."));
    l.note(tr("Login codes are forgotten when Smooth closes, unless you pin one. Notifications are only read while the home panel, the pill or login codes need them."));
    l.toggle(tr("Remember what I copy"), tr("Passwords from password managers are always skipped"), cfg.feeds.clipboard, |c| c.feeds.clipboard ^= true);
    l.section(tr("What goes online"));
    l.note(tr("GitHub is asked for new versions, unless you switch that off. The rest only if you switch it on: weather (Open-Meteo), calendars at the addresses you add, public contributions from GitHub. Web searches open in your browser."));
    l.button(tr("Your data"), "", tr("Open folder"), Act::Url(smooth_platform::util::data_dir().to_string_lossy().into_owned()));
    l.button(tr("Settings in a file"), tr("For another PC or to be safe. The addresses of your calendars are in it too"), tr("Save…"), Act::KeepSettings);
    l.button(tr("Settings from a file"), tr("Takes the place of what is set now"), tr("Load…"), Act::LoadSettings);
}

fn about(l: &mut List) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    l.section(smooth_core::APP);
    let u = &st.update;
    let repo = smooth_core::release::REPO;
    l.button("SmoothPet · GitHub", repo, tr("See what is new"), Act::Url(format!("https://github.com/{repo}/releases/latest")));
    let title = format!("SmoothPet V{}", crate::SMOOTHPET_VERSION);
    let last = || u.looked.map_or(String::new(), |t| tr("looked at {}").replace("{}", &st.clock(minutes(t))));
    match (&u.stage, u.newer()) {
        (Stage::Fetching(_) | Stage::Ready, _) => drop(l.row(&title, tr("Fetching the new version"), 0.0)),
        (_, Some(r)) => l.button(&title, &format!("{} SmoothPet {}", guide::lang("Available", "Đã có"), r.version), guide::lang("Review & install", "Xem và cài đặt"), Act::Open(What::Update)),
        (Stage::Looking, _) => drop(l.row(&title, tr("Looking for a new version…"), 0.0)),
        (Stage::Failed(e), _) => l.button(&title, e, tr("Look again"), Act::LookForUpdate),
        (Stage::Rest, None) if u.looked.is_some() => l.button(&title, &format!("{} · {}", guide::lang("No newer compatible release", "Chưa có bản mới tương thích"), last()), tr("Look again"), Act::LookForUpdate),
        (Stage::Rest, None) => l.button(&title, "", tr("Look for a new one"), Act::LookForUpdate),
    }
    l.toggle(tr("Look for new versions"), tr("Asks GitHub a few times a day; nothing is installed by itself"), cfg.general.updates, |c| c.general.updates ^= true);
    l.note(guide::lang("Updates use SmoothPet_Setup.exe for both applications.", "Bản cập nhật dùng SmoothPet_Setup.exe để cài cả hai ứng dụng."));
    l.note(tr("Free software under the GPL 3.0 licence. An independent project, not connected with Microsoft."));
    l.button(tr("Quit"), tr("The Windows taskbar comes back at once"), tr("Quit"), Act::Quit);
}

/// Limits from anywhere, in the format of `usage::own`.
const EXAMPLE: &str = r#"{"name": "Budget", "windows": [{"label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200}]}"#;

fn accent(l: &mut List) {
    let st = l.ui.st;
    let cur = st.cfg.look.accent.clone();
    let Some(q) = l.row(tr("Accent"), tr("Automatic follows the wallpaper"), 321.0) else { return };
    let c = l.ui.c;
    let choices = ["", "windows", "#7aa2f7", "#a78bfa", "#f472b6", "#fb7185", "#fb923c", "#facc15", "#4ade80", "#2dd4bf"];
    let mut x = q.right();
    for hex in choices.iter().rev() {
        let r = rect(x - 28.0, q.cy() - 13.0, 26.0, 26.0);
        x -= 31.0;
        let letter = match *hex {
            "" => "A",
            "windows" => "W",
            _ => "",
        };
        let own = st.look.accent.filter(|_| *hex == "windows").map(|c| smooth_core::color::readable(smooth_core::color::rgb(c)));
        let col = own.or(smooth_core::color::Color::parse(hex)).unwrap_or(st.accent);
        l.ui.p.circle(r.cx(), r.cy(), 10.0, col);
        if !letter.is_empty() {
            l.ui.center(letter, r, 11.0, 600, smooth_core::color::rgb(0x101014));
        }
        if *hex == cur {
            l.ui.p.ring(r.cx(), r.cy(), 12.6, 1.8, 1.0, c.text, c.text);
        }
        let v = hex.to_string();
        let name = match *hex {
            "" => tr("Automatic"),
            "windows" => tr("As in Windows"),
            _ => hex,
        };
        l.ui.spot(r, name, 13.0, Act::Set(Rc::new(move |c| c.look.accent = v.clone()))).role = Role::Radio(*hex == cur);
    }
}

fn short_url(u: &str) -> String {
    let host = u.split("//").nth(1).unwrap_or(u).split('/').next().unwrap_or(u);
    format!("{host}/…")
}

fn options(l: &mut List, title: &str, key: &'static str, d: i32, names: &[&str]) {
    let now = if key == "tint" && smooth_core::color::Color::parse(l.ui.st.cfg.studio.line("hex")).is_some() { -1 } else { l.ui.st.cfg.studio.get(key, d) };
    if names.len() > 6 {
        let title = vi(title);
        if !l.wanted(title, &names.join(" ")) {
            return;
        }
        let count = names.len().div_ceil(4);
        let a = l.a.cut_top(40. + count as f32 * 37.).inset(0., 3.);
        if l.dry {
            return;
        }
        let ui = &mut l.ui;
        ui.p.fill(a, 14., ui.c.card);
        let mut q = a.inset(12., 4.);
        ui.text(title, q.cut_top(26.).inset(4., 0.), 13.5, 500, ui.c.text);
        for (row, group) in names.chunks(4).enumerate() {
            let cells = q.cut_top(37.).inset(0., 2.).columns(4, 5.);
            for (i, (cell, label)) in cells.into_iter().zip(group).enumerate() {
                let v = (row * 4 + i) as i32;
                let on = now == v;
                ui.p.fill(cell, 10., if on { ui.c.accent } else { ui.c.well });
                ui.center(label, cell, 12.5, 600, if on { ui.c.on_accent } else { ui.c.text });
                let spot = ui.spot(
                    cell,
                    label,
                    10.,
                    Act::Set(Rc::new(move |c: &mut Config| {
                        if key == "ball" {
                            c.studio.values.insert("hidden_ball".into(), 0);
                        }
                        c.studio.values.insert(key.into(), v);
                    })),
                );
                spot.role = Role::Radio(on);
                spot.detail = title.into();
            }
        }
        return;
    }
    let items: Vec<_> = names
        .iter()
        .enumerate()
        .map(|(i, label)| {
            let v = i as i32;
            if key == "tint" {
                return (label.to_string(), now == v, Act::TintBar(v));
            }
            (
                label.to_string(),
                now == v,
                Act::Set(Rc::new(move |c: &mut Config| {
                    c.studio.values.insert(key.into(), v);
                    if key == "ball" {
                        c.studio.values.insert("hidden_ball".into(), 0);
                    }
                })),
            )
        })
        .collect();
    l.choose(title, "", &items);
}
fn amount(l: &mut List, title: &str, key: &'static str, d: i32, min: i32, max: i32) {
    let v = l.ui.st.cfg.studio.get(key, d).clamp(min, max);
    l.amount(title, &v.to_string(), (v - min) as f32 / (max - min) as f32, Slide::Studio(key, min, max));
}
fn switch(l: &mut List, title: &str, hint: &str, k: &'static str, d: bool) {
    let on = l.ui.st.cfg.studio.get(k, d as i32) != 0;
    l.switch(
        title,
        hint,
        on,
        Act::Set(Rc::new(move |c: &mut Config| {
            c.studio.values.insert(k.into(), (!on) as i32);
        })),
    );
}
fn pet_page(l: &mut List) {
    let st = l.ui.st;
    let zone = st.cfg.bar.zone(Island::Pet);
    if l.find.is_none() {
        let r = l.a.cut_top(52.);
        if !l.dry {
            let q = r.center(st.cfg.studio.width().min(r.w), 40.);
            l.ui.p.fill(q, 20., l.ui.c.well);
            st.pet.draw(l.ui.p, q, l.ui.c.text, &st.cfg.studio, false);
        }
    }
    l.section("Pet island");
    let places: Vec<_> = [("Off", None), ("Left", Some(Zone::Left)), ("Middle", Some(Zone::Middle)), ("Right", Some(Zone::Right))]
        .into_iter()
        .map(|(label, z)| {
            (
                label.to_owned(),
                zone == z,
                Act::Set(Rc::new(move |c: &mut Config| {
                    c.bar.put(Island::Pet, z);
                    for s in c.bar.screens.values_mut() {
                        s.without.retain(|i| *i != Island::Pet)
                    }
                })),
            )
        })
        .collect();
    let hint = l.room(Island::Pet);
    l.choose("Position", hint, &places);
    amount(l, "Length (px)", "length", 240, 128, 440);
    options(l, "Drawing", "drawing", 0, &["Smooth", "Pixel"]);
    options(
        l,
        "Pet skin",
        "skin",
        0,
        &[
            "British Blue",
            "Ginger",
            "Siamese",
            "Calico",
            "Tuxedo",
            "Persian",
            "Bengal",
            "Russian Blue",
            "Ragdoll",
            "Bombay",
            "Maine Coon",
            "Snowshoe",
            "Corgi",
            "Dalmatian",
            "Mouse",
            "Duck",
            "Mallard",
            "Husky",
            "White mouse",
            "Beagle",
            "Samoyed",
            "Mandarin duck",
        ],
    );
    let xp = st.cfg.studio.get("pet_xp", 0).max(0);
    let vi = smooth_core::i18n::language_code() == "vi";
    if let Some(q) = l.row(if vi { "Tiến hóa thú cưng" } else { "Pet Evolution" }, &format!("{} {} · {} XP", if vi { "Cấp" } else { "Level" }, 1 + xp / 30, xp), 208.) {
        let line = rect(q.right() - 198., q.cy() - 4., 198., 8.);
        l.ui.p.fill(line, 4., l.ui.c.track);
        let amount = (xp % 30) as f32 / 30.;
        if amount > 0. {
            l.ui.p.fill_gradient(rect(line.x, line.y, (line.w * amount).max(7.), 8.), 4., &[(0., l.ui.c.accent), (1., l.ui.c.good)], true);
        }
    }
    if xp >= 30 {
        switch(l, "Scarf", "Pet Evolution", "scarf", true);
    }
    if xp >= 60 {
        switch(l, "Star charm", "Pet Evolution", "star_charm", true);
    }
    if xp >= 90 {
        switch(l, "Moon coat", "Unlocked at 90 XP", "moon_coat", false);
    }
    l.note(if vi { "30 XP · khăn   60 XP · sao và nhảy đôi (5 lần nhấp)   90 XP · lông trăng" } else { "30 XP · scarf   60 XP · star and five-click jump   90 XP · Moon coat" });
    switch(l, "Pet Weather", "Use current local weather for the island", "pet_weather", false);
    switch(l, "Pet Emotion", "Dance with media and react to battery and build results", "emotion", true);
    l.section("Pet Party");
    options(l, "Pets on the island", "party", 0, &["Solo", "Duo", "Trio"]);
    let skins = [
        "British Blue",
        "Ginger",
        "Siamese",
        "Calico",
        "Tuxedo",
        "Persian",
        "Bengal",
        "Russian Blue",
        "Ragdoll",
        "Bombay",
        "Maine Coon",
        "Snowshoe",
        "Corgi",
        "Dalmatian",
        "Mouse",
        "Duck",
        "Mallard",
        "Husky",
        "White mouse",
        "Beagle",
        "Samoyed",
        "Mandarin duck",
    ];
    if st.cfg.studio.get("party", 0) > 0 {
        options(l, "Second pet", "guest1", 1, &skins);
    }
    if st.cfg.studio.get("party", 0) > 1 {
        options(l, "Third pet", "guest2", 4, &skins);
    }
    l.section("Scenery");
    options(
        l,
        "Background",
        "scene",
        0,
        &["Moon lake", "Sakura", "Pines", "Sunset", "Aurora", "Dunes", "Lagoon", "City lights", "Alpine", "Lavender", "Candy", "Grass", "Rain", "Snow", "Storm", "Mist"],
    );
    amount(l, "Walk speed (%)", "speed", 100, 30, 220);
    amount(l, "Sleep after (s)", "nap", 16, 5, 120);
    switch(l, "Speech bubbles", "Right-click for food and happiness", "talk", true);
    l.note("1 click · pet     2 · feed     3 · yarn     4 · dance");
}
fn cursor_page(l: &mut List) {
    let st = l.ui.st;
    l.section("PetCursor 3D");
    switch(l, "Enable PetCursor", &st.cursor_status, "cursor", false);
    if st.cfg.studio.get("cursor", 0) != 0 {
        l.button("Reconnect", "After closing a standalone copy", "Retry", Act::Cursor("retry"));
    }
    if st.cfg.studio.get("cursor", 0) != 0 && !st.cursor_info.options.is_empty() {
        l.section("PetCursor · Extensions");
        for item in &st.cursor_info.options {
            let value = st.cfg.studio.get(&item.key, item.default);
            let value = if (0..item.choices.len() as i32).contains(&value) { value } else { item.default };
            let picks: Vec<_> = item
                .choices
                .iter()
                .enumerate()
                .map(|(i, name)| {
                    let key = item.key.clone();
                    (
                        name.to_owned(),
                        value == i as i32,
                        Act::Set(Rc::new(move |cfg: &mut Config| {
                            cfg.studio.values.insert(key.clone(), i as i32);
                        })),
                    )
                })
                .collect();
            l.choose(&item.label, "", &picks);
        }
        l.section("Character & motion");
    }
    l.switch("Start Smooth with Windows", "Includes PetCursor when enabled", st.autostart, Act::Autostart(!st.autostart));
    switch(l, "Interactive Pet World", "Climb, sit and visit the island when idle", "world", true);
    if st.cfg.studio.get("cursor", 0) != 0 && st.cfg.studio.get("world", 1) != 0 {
        l.button("Play together", "Invite PetCursor to the island", "Visit", Act::Cursor("visit"));
    }
    switch(l, "Hide character", "Temporary shortcut shown above", "hide", false);
    options(
        l,
        "Character",
        "coat",
        0,
        &["Black", "Orange", "Tuxedo", "Calico", "Siamese", "White", "Maine Coon", "Dog", "Hamster", "Rabbit", "Goose", "Corgi", "Dalmatian", "Husky", "Coral Reef", "Beagle", "Samoyed", "Sea Turtle", "Jellyfish", "Octopus", "Manta Ray", "Pufferfish", "Clownfish", "Blue Tang", "Bannerfish", "Lagoon"],
    );
    if matches!(st.cfg.studio.get("coat", 0), 14 | 17..=25) && st.cfg.studio.get("cursor",0)!=0 {
        l.note(guide::lang("Left click to feed, double click for hearts. Right click for a trick. Hold to repeat or scroll for waves.",
          "Nhấp trái cho ăn, nhấp đúp thả tim. Nhấp phải để biểu diễn. Giữ để lặp lại, cuộn tạo sóng."));
    }
    amount(l, "Size (%)", "scale", 100, 35, 300);
    options(l, "Language", "language", 0, &["EN", "日本語", "中文", "Auto"]);
    amount(l, "Pet volume (%)", "volume", 50, 0, 100);
    amount(l, "Frame limit", "fps", 60, 15, 60);
    switch(l, "Low power", "Limit animation to 15 FPS", "eco", false);
    amount(l, "Pet room size (%)", "room_size", 80, 50, 120);
    options(l, "Grooming", "groom", 0, &["40 s", "20 s", "60 s", "Off"]);
    l.section("Ball");
    switch(l, "Hide ball", "Keep type and colour", "hidden_ball", false);
    options(l, "Type", "ball", 0, &["Yarn", "Basket", "Tennis", "Beach", "Dots", "Marble", "Rubber", "Football", "Star"]);
    options(l, "Colour", "ball_color", 0, &["Honey", "Coral", "Pink", "Purple", "Blue", "Teal", "Green", "Silver"]);
    options(l, "Size", "ball_size", 1, &["S", "M", "L"]);
    l.section("Preview · enable PetCursor first");
    if matches!(st.cfg.studio.get("coat",0),14|17..=25) && st.cfg.studio.get("cursor",0)!=0 {
        l.button(guide::lang("Marine trick","Biểu diễn dưới nước"),guide::lang("Try the right-click action","Thử hiệu ứng chuột phải"),
            guide::lang("Play","Xem"),Act::Cursor("reef-swirl"));
    }
    for (k, title) in [("room", "Test room · 15 s"), ("groom", "Grooming · cats"), ("meow", "Voice"), ("loading", "Loading"), ("reload", "Apply again")] {
        let coat = st.cfg.studio.get("coat", 0);
        if (matches!(coat,14|17..=25) && matches!(k,"meow"|"loading")) || (k == "room" && (8..10).contains(&coat)) || (k == "groom" && coat >= 7) {
            continue;
        }
        if st.cfg.studio.get("cursor", 0) != 0 {
            l.button(title, "", "Run", Act::Cursor(k));
        }
    }
    let v: Vec<_> = [("↖", "angle-135"), ("↑", "angle-90"), ("↗", "angle-45"), ("←", "angle180"), ("→", "angle0")].into_iter().map(|(name, k)| (name.to_string(), false, Act::Cursor(k))).collect();
    if st.cfg.studio.get("cursor", 0) != 0 {
        l.choose("Loading angle", "", &v);
    }
    l.section("Pointer");
    options(l, "Dot", "dot", 0, &["Off", "Smart", "Always"]);
    amount(l, "Radius", "radius", 4, 1, 32);
    amount(l, "Outline", "outline", 1, 0, 8);
    l.field("Fill colour", "", Field::Studio("fill"), "#FFFFFF");
    l.field("Stroke colour", "", Field::Studio("stroke"), "#000000");
    l.section("Motion");
    for (k, title, d, lo, hi) in [
        ("x", "Offset X", 0, -150, 150),
        ("y", "Offset Y", 0, -150, 150),
        ("spring", "Spring", 170, 20, 800),
        ("damping", "Damping × 10", 205, 40, 1200),
        ("sit", "Sit after (0.1 s)", 10, 0, 200),
        ("sleep", "Other pets · sleep (0.1 s)", 22, 1, 600),
        ("room_cat", "Cat, dog & fish room (s)", 120, 10, 600),
        ("room_goose", "Goose pond (s)", 90, 10, 600),
    ] {
        amount(l, title, k, d, lo, hi);
    }
    l.section("External sprite · absolute paths");
    l.field("PNG", "", Field::Studio("png"), "C:\\…\\cat.png");
    l.field("Metadata", "", Field::Studio("meta"), "TOML / JSON");
}

#[cfg(test)]
mod studio_tests {
    use super::*;
    use crate::ui::tests::{screen, state, Easel};
    fn select(e: &Easel, st: &mut State, page: Page, label: &str) {
        let out = e.draw(st, screen(1080.), (612., 2850.), |ui| body(ui, page));
        let spot = out.spots.iter().find(|s| s.label == label).unwrap_or_else(|| panic!("missing {label}"));
        let Act::Set(apply) = &spot.act else { panic!("wrong action for {label}") };
        apply(&mut st.cfg);
        st.cfg.repair();
        st.cfg = Config::parse(&st.cfg.text().unwrap());
    }
    #[test]
    fn studio_controls_survive_repaint() {
        let e = Easel::new();
        let mut st = state();
        for label in ["Left", "Maine Coon", "Aurora", "Pixel"] {
            select(&e, &mut st, Page::Pet, label);
        }
        st.cfg.studio.values.insert("hidden_ball".into(), 1);
        for label in ["Enable PetCursor", "Goose", "Tennis", "Silver", "Smart"] {
            select(&e, &mut st, Page::Cursor, label);
        }
        for (k, v) in [("skin", 10), ("scene", 4), ("drawing", 1), ("coat", 10), ("cursor", 1), ("ball", 2), ("ball_color", 7), ("dot", 1)] {
            assert_eq!(st.cfg.studio.get(k, -1), v, "{k}");
        }
        assert_eq!(st.cfg.studio.get("hidden_ball", 1), 0);
        assert_eq!(st.cfg.bar.zone(Island::Pet), Some(Zone::Left));
        let spots = e.draw(&st, screen(1080.), (612., 2900.), |ui| body(ui, Page::Cursor)).spots;
        assert!(spots.iter().any(|s| s.label == "Enable PetCursor" && matches!(s.role, Role::Toggle(true))));
        let bar = e.draw(&st, screen(1080.), (240., 40.), |ui| super::super::bar::draw(ui, Island::Apps));
        assert!(bar.spots.iter().any(|s| matches!(s.act, Act::Sweep)));
        assert!(bar.spots.iter().any(|s| matches!(s.act, Act::Gear)));
    }
    #[test]
    fn independent_cursor_options_are_drawn_and_saved() {
        let e = Easel::new();
        let mut st = state();
        st.cursor_info = crate::cursor::describe(r#"{"protocol":1,"version":"5","options":[{"key":"future","label":"Future","choices":["Mild","Turbo"],"default":0}]}"#).unwrap();
        select(&e, &mut st, Page::Cursor, "Enable PetCursor");
        select(&e, &mut st, Page::Cursor, "Turbo");
        assert_eq!(st.cfg.studio.get("pc_future", 0), 1);
    }
    #[test]
    fn hub_tabs_and_settings_controls() {
        let e = Easel::new();
        let mut st = state();
        let ctx = screen(1080.);
        let a = e.draw(&st, ctx, (880., 620.), |ui| draw(ui, Page::Bar));
        assert!(a.spots.iter().any(|s| matches!(s.act, Act::MinimizeSettings)));
        let a = e.draw(&st, ctx, (612., 2900.), |ui| body(ui, Page::Bar));
        assert_eq!(a.spots.iter().filter(|s| matches!(s.act, Act::TintBar(_))).count(), 10);
        let a = e.draw(&st, ctx, (420., 46.), |ui| super::super::bar::draw(ui, Island::Pill));
        assert!(a.spots.iter().any(|s| matches!(s.act, Act::Toggle(What::Widget(Island::Pill)))));
        for tab in 0..3 {
            st.deck = (tab, 0);
            let a = e.draw(&st, ctx, (436., 364.), super::super::hub::draw);
            assert!(a.spots.iter().any(|s| matches!(s.act, Act::Deck(2, 0))));
            assert!(a.spots.iter().any(|s| match tab {
                0 => matches!(s.act, Act::Slide(Slide::Volume)),
                1 => matches!(s.act, Act::Open(What::Widget(Island::Cpu))),
                _ => matches!(s.act, Act::Timer(900)),
            }));
        }
    }
    #[test]
    fn hub_hides_window_titles_on_request() {
        let mut st = state();
        let w = smooth_platform::wins::Win { hwnd: 5, title: "My private file".into(), aumid: String::new(), exe: "editor.exe".into(), pid: 1, minimized: false, monitor: 1 };
        assert_eq!(super::super::hub::title(&st, &w), "My private file");
        st.cfg.studio.values.insert("private".into(), 1);
        assert_eq!(super::super::hub::title(&st, &w), "editor");
    }
}
