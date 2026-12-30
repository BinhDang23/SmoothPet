use super::*;

pub(super) fn lang<'a>(en: &'a str, vi: &'a str) -> &'a str {
    if smooth_core::i18n::language_code() == "vi" {
        vi
    } else {
        en
    }
}

struct Lesson {
    page: Page,
    title: &'static str,
    text: &'static str,
}

impl Lesson {
    fn matches(&self, query: &str) -> bool {
        query.is_empty() || mentions(query, &[self.title, self.text, page(self.page).1])
    }
}

fn localized(line: &str) -> &str {
    let (en, vi) = line.split_once('|').unwrap_or((line, line));
    lang(en, vi)
}

fn lessons() -> &'static [Lesson] {
    use std::sync::OnceLock;
    static DATA: OnceLock<Vec<Lesson>> = OnceLock::new();
    DATA.get_or_init(|| {
        use Page::*;
        let pages = [General, General, Look, Bar, Islands, Pet, Pet, Cursor, Cursor, Cursor, Islands, Islands, Apps, Apps, Home, Quick, Search, Alerts, Keys, Ai, Feeds, Privacy, About, About];
        static CONTENT: OnceLock<String> = OnceLock::new();
        let mut blocks = CONTENT.get_or_init(|| include_str!("guide.txt").replace("\r\n", "\n")).split("\n\n");
        pages
            .into_iter()
            .zip(&mut blocks)
            .filter_map(|(page, block)| {
                let (title, text) = block.split_once('\n')?;
                Some(Lesson { page, title, text })
            })
            .collect()
    })
}

pub(super) fn header(ui: &mut Ui, a: &mut Rect) {
    let mut bar = a.cut_top(36.);
    ui.button(bar.cut_right(114.), None, lang("↑ Back to top", "↑ Về đầu"), Kind::Normal, Act::GuideTop);
    bar.cut_right(8.);
    ui.button(bar.cut_right(110.), None, lang("Contents", "Mục lục"), Kind::Normal, Act::GuideTopic(None));
    bar.cut_right(8.);
    if !ui.st.draft(Field::Guide).is_empty() {
        ui.icon_button(bar.cut_right(32.), g::CLOSE, lang("Clear search", "Xóa từ khóa"), Act::ClearGuide);
        bar.cut_right(4.);
    }
    ui.field(bar, Field::Guide, lang("Search the guide…", "Tìm trong hướng dẫn…"), Some(g::SEARCH), 13.);
    a.cut_top(8.);
}

pub(super) fn body(l: &mut List) {
    if l.find.is_some() {
        return;
    }
    let all = lessons();
    let c = l.ui.c;
    if let Some((i, lesson)) = l.ui.st.guide_topic.and_then(|i| all.get(i).map(|x| (i, x))) {
        let title = localized(lesson.title);
        l.button(title, page(lesson.page).1, lang("Open settings", "Mở cài đặt"), Act::Open(What::Settings(lesson.page)));
        for (j, line) in lesson.text.lines().enumerate() {
            let s = localized(line);
            let w = l.a.w - 68.;
            let h = l.ui.p.shared().measure(s, 13.5, 400, Some(w)).1.ceil() + 2.;
            let r = l.a.cut_top(h.max(24.) + 25.).inset(0., 3.);
            if !l.dry {
                l.ui.p.fill(r, 14., c.card);
                let mut q = r.inset(14., 0.);
                let step = q.cut_left(26.).center(26., 26.);
                let hit = !l.ui.st.draft(Field::Guide).trim().is_empty() && mentions(l.ui.st.draft(Field::Guide), &[line]);
                l.ui.p.fill(step, 13., if hit { c.accent } else { c.well });
                l.ui.center(&(j + 1).to_string(), step, 13., 600, if hit { c.on_accent } else { c.accent });
                q.cut_left(12.);
                l.ui.para(s, rect(q.x, q.cy() - h / 2., w, h), 13.5, c.text);
            }
        }
        let mut foot = l.a.cut_top(50.).inset(0., 6.);
        if !l.dry {
            let left = foot.cut_left(foot.w / 2. - 4.);
            foot.cut_left(8.);
            if i > 0 {
                l.ui.button(left, None, lang("← Previous", "← Bài trước"), Kind::Normal, Act::GuideTopic(Some(i - 1)));
            }
            if i + 1 < all.len() {
                l.ui.button(foot, None, lang("Next →", "Bài tiếp →"), Kind::Normal, Act::GuideTopic(Some(i + 1)));
            }
        }
        return;
    }
    let q = l.ui.st.draft(Field::Guide).trim();
    let indices: Vec<_> = all.iter().enumerate().filter(|(_, x)| x.matches(q)).collect();
    let caption = if q.is_empty() {
        lang("Choose a topic to see the steps", "Chọn một chủ đề để xem từng bước")
    } else if indices.is_empty() {
        lang("No matches. Try “room”, “audio” or “XP”.", "Không tìm thấy. Thử “phong”, “âm thanh” hoặc “XP”.")
    } else {
        lang("Matching topics", "Chủ đề phù hợp")
    };
    let header = l.a.cut_top(36.).inset(5., 0.);
    if !l.dry {
        l.ui.text(&format!("{}   ·   {}", caption, indices.len()), header, 13., 600, c.dim);
    }
    for pair in indices.chunks(2) {
        let mut row = l.a.cut_top(64.).inset(0., 3.);
        if l.dry {
            continue;
        }
        let width = (row.w - 8.) / 2.;
        for &(i, lesson) in pair {
            let r = row.cut_left(width);
            row.cut_left(8.);
            let title = localized(lesson.title);
            l.ui.p.fill(r, 14., c.card);
            l.ui.spot(r, title, 14., Act::GuideTopic(Some(i))).tip = Some(title.into());
            let mut text = r.inset(12., 7.);
            l.ui.p.icon(page(lesson.page).0, text.cut_left(25.), 16., c.accent);
            text.cut_left(7.);
            l.ui.text(title, text.cut_top(23.), 13.5, 600, c.text);
            l.ui.text(&format!("{:02}    ·    {}", i + 1, page(lesson.page).1), text, 11.5, 400, c.dim);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::tests::{screen, state, Easel};
    #[test]
    fn guide_bilingual_index_and_links() {
        let all = lessons();
        assert_eq!(all.len(), 24);
        assert_eq!(Page::ALL.iter().rev().take(2).copied().collect::<Vec<_>>(), [Page::About, Page::Guide]);
        assert!(all[8].matches("kich thuoc phong"));
        assert!(all[8].matches("ROOM SIZE"));
        assert!(!all[8].matches("not-a-real-word"));
        let e = Easel::new();
        let mut st = state();
        for (i, x) in all.iter().enumerate() {
            assert!(x.text.lines().count() >= 3);
            assert!(x.text.lines().chain([x.title]).all(|s| s.split_once('|').is_some_and(|(a, b)| !a.is_empty() && !b.is_empty())));
            st.guide_topic = Some(i);
            let out = e.draw(&st, screen(1080.), (612., 1200.), |ui| super::super::body(ui, Page::Guide));
            assert!(out.spots.iter().any(|s| matches!(s.act,Act::Open(What::Settings(p)) if p==x.page)));
        }
        st.guide_topic = None;
        let out = e.draw(&st, screen(1080.), (612., 1200.), |ui| super::super::body(ui, Page::Guide));
        assert_eq!(out.spots.iter().filter(|s| matches!(s.act, Act::GuideTopic(Some(_)))).count(), 24);
    }
}
