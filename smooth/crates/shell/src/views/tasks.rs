//! What is running, how much memory it holds, and a way to end it.
use crate::state::{Act, Field, State};
use crate::ui::Ui;
use crate::state::IconRef;
use smooth_core::color::rgb;
use smooth_core::Rect;
use smooth_platform::procs::Task;

pub const ROWS: usize = 6;

/// Those that match what was typed, in the chosen order.
pub fn shown(st: &State) -> Vec<&Task> {
    let q = st.draft(Field::Tasks).trim().to_lowercase();
    let mut v: Vec<&Task> = st.procs.iter().filter(|t| t.name.to_lowercase().contains(&q)).collect();
    match st.task_sort {
        1 => v.sort_by_key(|t| t.bytes),
        2 => v.sort_by_key(|t| t.name.to_lowercase()),
        _ => v.sort_by_key(|t| std::cmp::Reverse(t.bytes)),
    }
    v
}

fn gb(bytes: u64) -> f64 {
    bytes as f64 / (1u64 << 30) as f64
}

pub fn draw(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let vi = smooth_core::i18n::language_code() == "vi";
    let t = |v: &'static str, e: &'static str| if vi { v } else { e };
    let orders = [t("RAM cao → thấp", "RAM high → low"), t("RAM thấp → cao", "RAM low → high"), t("Tên A → Z", "Name A → Z")];
    ui.text(t("Tác vụ đang chạy", "Running tasks"), a.cut_top(22.), 14., 700, c.text);
    a.cut_top(10.);
    let mut tools = a.cut_top(36.);
    let order = tools.cut_right(150.);
    tools.cut_right(8.);
    ui.field(tools, Field::Tasks, t("Tìm tác vụ…", "Search tasks…"), None, 14.);
    ui.p.fill(order, 10., c.card);
    ui.center(&format!("{}  ⌄", orders[usize::from(st.task_sort) % 3]), order, 12.5, 500, c.text);
    ui.spot(order, t("Sắp xếp", "Sort"), 10., Act::SortTasks);
    a.cut_top(10.);
    let menu = a;
    let foot = a.cut_bottom(24.);
    let list = shown(st);
    let h = (a.h / ROWS as f32).min(42.);
    let first = st.deck.1.min(list.len().saturating_sub(ROWS));
    for task in list.iter().skip(first).take(ROWS) {
        let mut r = a.cut_top(h);
        let step = st.ending.as_ref().filter(|e| e.0 == task.name).map_or(0, |e| e.1);
        let fade = 1.0 - f32::from(step) / 8.0;
        r.x += f32::from(step) * 6.0;
        let mut end = r.cut_right(70.).center(66., 26.);
        end.x -= 2.;
        if !st.sort_open && step == 0 {
            ui.spot(r, &task.name, 10., Act::ProcRow);
        }
        r.cut_left(4.);
        let pic = r.cut_left(28.).center(28., 28.);
        // The logo of the app it belongs to, else the one in its program file.
        let app = st.wins.iter().find(|w| task.pids.contains(&w.pid)).and_then(|w| st.owner.get(&w.hwnd));
        ui.picture(&app.map_or_else(|| IconRef::File(task.path.clone()), |id| IconRef::App(id.clone())), pic);
        let size = r.cut_right(64.);
        ui.center(&format!("{:.2} GB", gb(task.bytes)), size, 12.5, 500, rgb(0xffcf73).alpha(fade));
        ui.text(task.name.trim_end_matches(".exe"), r.inset(8., 0.), 13.5, 400, c.text.alpha(fade));
        let hot = st.hot_end.as_deref() == Some(task.name.as_str());
        ui.p.fill(end, 9., if hot { rgb(0xe5484d).alpha(fade) } else { c.card });
        ui.center("End task", end, 12., 400, c.text.alpha(fade));
        if !st.sort_open && step == 0 {
            ui.spot(end, &format!("End task {}", task.name), 9., Act::EndProc(task.name.clone()));
        }
    }
    if list.is_empty() {
        ui.center(t("Không tìm thấy", "Nothing found"), a, 13., 400, c.dim);
    }
    let total: u64 = st.procs.iter().map(|x| x.bytes).sum();
    let note = format!("{} {}  ·  {:.2} GB RAM", st.procs.len(), t("tác vụ", "tasks"), gb(total));
    ui.text(&note, foot, 13., 400, c.dim);
    if st.sort_open {
        let mut m = menu;
        let mut m = m.cut_top(100.);
        m.cut_left(m.w - 150.);
        ui.p.fill(m, 10., if st.pal.dark { rgb(0x15151f) } else { rgb(0xffffff) });
        let mut m = m.inset(4., 5.);
        for (i, name) in orders.iter().enumerate() {
            let row = m.cut_top(30.);
            if usize::from(st.task_sort) == i {
                ui.p.fill(row, 7., c.accent.alpha(0.3));
            }
            ui.center(name, row, 12.5, 500, c.text);
            ui.spot(row, name, 7., Act::SortBy(i as u8));
        }
    }
}
