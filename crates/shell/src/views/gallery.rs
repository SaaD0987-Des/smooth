//! The gallery of widgets in the settings. Each one is painted by the code that paints it on the bar.
use super::{bar, settings};
use crate::layout;
use crate::state::*;
use crate::surface::bar_palette;
use crate::ui::*;
use smooth_compose::Painter;
use smooth_core::color::{Color, Palette};
use smooth_core::config::{Bar, Config, Island};
use smooth_core::date::Date;
use smooth_core::feeds::{Sky, Weather};
use smooth_core::i18n::tr;
use smooth_core::usage::{Plan, Window};
use smooth_core::{rect, Rect};
use std::rc::Rc;

const COLUMNS: usize = 3;

const GAP: f32 = 10.0;
/// How high the picture of a widget is, and the line with its name.
const PICTURE: f32 = 84.0;
const LABEL: f32 = 28.0;
const ROUND: f32 = 14.0;

/// The first two are not kinds of widgets.
const SHELVES: [Shelf; 6] = [Shelf::All, Shelf::OnBar, Shelf::System, Shelf::Time, Shelf::Apps, Shelf::Accounts];

fn shelf_name(s: Shelf) -> &'static str {
    match s {
        Shelf::All => tr("All"),
        Shelf::OnBar => tr("On the bar"),
        Shelf::System => tr("System"),
        Shelf::Time => tr("Time"),
        Shelf::Apps => tr("Apps"),

        Shelf::Accounts => tr("Accounts"),
    }
}
fn shelf_of(i: Island) -> Shelf {
    match i {
        Island::Status | Island::ScreenTime | Island::Clock | Island::World | Island::Date | Island::Progress | Island::Weather => Shelf::Time,
        Island::Timer | Island::Focus | Island::Stopwatch | Island::Agenda | Island::DayLine => Shelf::Time,
        Island::Apps | Island::Pill | Island::Wallpaper | Island::ShowDesktop => Shelf::Apps,
        Island::Player | Island::Todo | Island::Note | Island::Whatsapp | Island::Currency => Shelf::Apps,
        Island::Recent | Island::Bin | Island::Search | Island::Capture | Island::Coin => Shelf::Apps,
        Island::Ai | Island::Github | Island::Leetcode | Island::Claude | Island::Chatgpt | Island::Inbox => Shelf::Accounts,
        i if smooth_core::services::counted(i) => Shelf::Accounts,
        _ => Shelf::System,
    }
}
/// The widgets on a shelf. Whoever searches gets those from all of them.
fn found(st: &State, s: Shelf) -> Vec<Island> {
    let q = st.draft(Field::Widgets).trim().to_lowercase();
    let fits = |i: &Island| match s {
        _ if !q.is_empty() => settings::island_name(*i).to_lowercase().contains(&q) || shelf_name(shelf_of(*i)).to_lowercase().contains(&q),

        Shelf::All => true,
        Shelf::OnBar => st.cfg.bar.shown(*i),
        s => shelf_of(*i) == s,
    };
    Bar::DEFAULT_ORDER.into_iter().filter(fits).collect()
}

/// Made-up numbers for the widgets of accounts nobody has connected yet.
fn sample(st: &State) -> State {
    let mut s = State::new(st.cfg.clone(), st.look);
    (s.pal, s.now) = (st.pal, st.now);
    let day = Date::of(s.now);
    s.github = (0..7).map(|i| (day.add(-i), [3, 1, 4, 0, 2, 1, 3][i as usize], 5)).collect();
    s.cfg.ai.accounts.clear();
    let plan = |id: &str, name: &str, used: f32| {
        let window = Window { label: String::new(), used, resets_at: 0, length: 5 * 3600 };

        Plan { id: id.into(), name: name.into(), maker: name.into(), windows: vec![window], seen: 0, spare: 0 }
    };
    s.accounts = vec![plan("claude", "Claude", 42.0), plan("codex", "Codex", 68.0)];
    s.battery = Some(smooth_platform::power::Battery { percent: 78, charging: false, plugged: false, saver: false, minutes: Some(312) });
    s.screens = vec![smooth_platform::power::Screen { monitor: st.monitor, level: 0.7 }];
    s.track = Some(smooth_platform::media::Track {
        app: String::new(),
        title: "Northern Lights".into(),
        artist: "The Quiet Hours".into(),
        cover: None,
        playing: false,
        position: 80.0,
        duration: 200.0,
        at: std::time::Instant::now(),
        can_next: true,
        can_prev: true,
        can_seek: false,
        sources: 1,
    });
    s.rates = Some(smooth_core::config::Money::ALL.iter().map(|m| (m.code().to_string(), 1.0 + *m as i32 as f64 * 0.25)).collect());
    let line = (0..96).map(|i| 0.5 + 0.4 * (i as f32 * 0.12).sin()).collect();
    s.coin = Some((s.cfg.widgets.coin, smooth_core::feeds::CoinDay { price: 1234.5, change: 0.021, line }));
    s.leet = Some(smooth_core::feeds::Leet { solved: 148, easy: 80, medium: 60, hard: 8, streak: 12 });
    s.hub = Hub::On(smooth_core::feeds::Inbox { login: "ada".into(), unread: 4, pulls: 2, stars: 128 });
    s.ties = smooth_core::services::Service::ALL.map(|x| (x, Tie::On(x.sample()))).into();
    s.opencode = Some(smooth_core::services::Service::Supabase.sample());
    s.weather = Some(Weather {
        temp: 18.0,
        feels: 17.0,
        wind: 11.0,
        humidity: 55.0,
        sky: Sky::Partly,
        day: true,
        hours: (0..24u8).map(|i| ((9 + i) % 24, 18.0 + (i % 6) as f32, if i % 3 == 0 { Sky::Clear } else { Sky::Partly }, 0.0)).collect(),
        days: (0..7).map(|i| (day.add(i), 9.0, 19.0, if i % 2 == 0 { Sky::Partly } else { Sky::Clear })).collect(),
        sun: Some((6 * 60 + 12, 19 * 60 + 48)),
    });
    s
}

/// Paints the gallery from the top of `a`, or only measures it. Returns how high it is.
pub fn draw(ui: &mut Ui, a: Rect, dry: bool) -> f32 {
    let (st, c, top) = (ui.st, ui.c, a.y);
    let mut a = a;
    head(ui, &mut a, tr("Your bar"), dry);
    let view = a.cut_top(76.0);
    a.cut_top(10.0);
    let search = a.cut_top(36.0);
    a.cut_top(8.0);
    let shelves = a.cut_top(36.0);

    let hint = a.cut_top(30.0);
    if !dry {
        strip(ui, view);
        ui.field(search, Field::Widgets, tr("Search widgets"), Some(g::SEARCH), 13.0);
        let items: Vec<_> = SHELVES.iter().map(|s| (shelf_name(*s).to_string(), *s == st.shelf, Act::Shelf(*s))).collect();
        ui.segments(shelves, &items);
        ui.text(tr("Click a picture to add or remove it. The three dots show what can be changed."), hint.inset(4.0, 0.0), 12.5, 400, c.dim);
    }
    // All of them stand under the names of their shelves, anything less in one piece.
    let one = st.shelf != Shelf::All || !st.draft(Field::Widgets).trim().is_empty();
    let kinds: &[Shelf] = if one { &[] } else { &SHELVES[2..] };
    let mut groups: Vec<(&str, Vec<Island>)> = kinds.iter().map(|s| (shelf_name(*s), found(st, *s))).collect();
    if one {
        groups.push(("", found(st, st.shelf)));
    }
    for (name, list) in &groups {
        if !name.is_empty() {
            head(ui, &mut a, name, dry);
        }
        for some in list.chunks(COLUMNS) {
            let row = a.cut_top(PICTURE + LABEL);
            a.cut_top(GAP);
            if dry {
                continue;
            }
            for (i, cell) in some.iter().zip(row.columns(COLUMNS, GAP)) {
                tile(ui, *i, cell);
            }
        }
    }
    if groups.iter().all(|g| g.1.is_empty()) {
        let r = a.cut_top(110.0);

        if !dry {
            ui.empty(r, g::SEARCH, tr("Nothing found"), "");
        }
    }
    a.y - top
}

fn head(ui: &Ui, a: &mut Rect, s: &str, dry: bool) {
    a.cut_top(8.0);
    let r = a.cut_top(28.0);
    if !dry {
        ui.text(s, r.inset(4.0, 0.0), 12.5, 600, ui.c.dim);
    }
}
/// What the glass stands on: the desktop, as on the screen.
fn backdrop(ui: &Ui, r: Rect) {
    match &ui.st.wallpaper {
        Some(b) => ui.p.image(b, r, ROUND, 1.0),
        None => ui.p.fill(r, ROUND, ui.c.well),
    }
}
fn glass(p: &Painter, st: &State, pal: &Palette, r: Rect, k: f32) {
    let q = st.cfg.bar.corner_radius.min(r.h / k / 2.0) * k;
    p.fill_gradient(r, q, &[(0.0, pal.tint.0), (1.0, pal.tint.1)], false);
    p.stroke(r, q, 1.0, pal.rim);
}
fn picture(p: &mut Painter, st: &State, ctx: Ctx, i: Island, r: Rect, k: f32, pal: Palette) {
    p.zoomed((r.x, r.y), k, (r.w / k, r.h / k), |p| bar::still(p, st, ctx, i, pal));
}
/// A few words that can be read on any wallpaper.
fn chip(ui: &Ui, s: &str, r: Rect) {
    ui.p.fill(r, r.h / 2.0, Color::BLACK.alpha(0.55));

    ui.center(s, r, 11.5, 600, Color::WHITE);
}

/// The whole bar, as small as it takes.
fn strip(ui: &mut Ui, r: Rect) {
    let (st, pal) = (ui.st, bar_palette(ui.st));
    backdrop(ui, r);
    let mut ctx = ui.ctx;
    let mut places = layout::islands(st, ui.p.shared(), &mut ctx, None, None);
    // The button for the desktop may stand in the far corner. Here it comes next to the others.
    if let [.., before, last] = &mut places[..] {
        if last.0 == Island::ShowDesktop {
            last.1.x = before.1.right() + layout::GAP;
        }
    }
    if places.is_empty() {
        return;
    }
    let left = places.iter().map(|p| p.1.x).fold(f32::MAX, f32::min);
    let right = places.iter().map(|p| p.1.right()).fold(f32::MIN, f32::max);
    let top = places.iter().map(|p| p.1.y).fold(f32::MAX, f32::min);
    let bottom = places.iter().map(|p| p.1.bottom()).fold(f32::MIN, f32::max);
    let (w, h) = ((right - left).max(1.0), (bottom - top).max(1.0));
    let k = ((r.w - 24.0) / w).min((r.h - 16.0) / h).min(1.0);
    let (x, y) = (r.cx() - w * k / 2.0, r.cy() - h * k / 2.0);
    let put = |q: Rect| rect(x + (q.x - left) * k, y + (q.y - top) * k, q.w * k, q.h * k);
    let joined = st.cfg.bar.one_bar;
    if joined {
        for (run, dividers) in layout::joined_runs(&places, None) {
            let q = put(run);
            glass(ui.p, st, &pal, q, k);
            for d in dividers {
                ui.p.fill(rect(q.x + d * k, q.y + 10.0 * k, 1.0, (q.h - 20.0 * k).max(1.0)), 0.5, pal.rim.alpha(0.6));
            }
        }
    }
    for (i, q) in places {
        if !joined || i == Island::ShowDesktop {
            glass(ui.p, st, &pal, put(q), k);
        }
        picture(ui.p, st, ctx, i, put(q), k, pal);
    }
}

fn tile(ui: &mut Ui, i: Island, r: Rect) {
    let (st, c, pal) = (ui.st, ui.c, bar_palette(ui.st));
    let mut a = r;
    let view = a.cut_top(PICTURE);

    backdrop(ui, view);
    let made = (!bar::connected(st, i)).then(|| sample(st));
    let from = made.as_ref().unwrap_or(st);
    let ctx = Ctx { apps: 3, ..ui.ctx };
    let (w, h) = bar::size(from, ui.p.shared(), ctx, i);
    if w >= 1.0 {
        let k = ((view.w - 20.0) / w).min(1.0);
        let q = view.center(w * k, h * k);
        glass(ui.p, st, &pal, q, k);
        picture(ui.p, from, ctx, i, q, k, pal);
    } else {
        // The tray has nothing to show before an icon is pinned.
        let words = tr("No tray icons");
        chip(ui, words, view.center(ui.p.measure(words, 11.5, 600) + 24.0, 26.0));
    }
    let on = st.cfg.bar.shown(i);

    if on {
        ui.p.stroke(view, ROUND, 2.0, c.accent);
        ui.p.circle(view.x + 16.0, view.y + 16.0, 9.0, c.accent);
        ui.p.icon(g::CHECK, rect(view.x + 7.0, view.y + 7.0, 18.0, 18.0), 10.0, c.on_accent);
    }
    if made.is_some() {
        let words = tr("Sample");
        let w = ui.p.measure(words, 11.5, 600) + 16.0;
        chip(ui, words, rect(view.right() - w - 7.0, view.y + 7.0, w, 18.0));
    }
    // The last one stays, as everywhere.
    let last = on && st.cfg.bar.order.iter().filter(|x| st.cfg.bar.shown(**x)).count() <= 1;
    let act = match (on, last) {
        (true, true) => Act::None,
        (true, false) => Act::RemoveWidget(i),
        (false, _) => Act::Set(Rc::new(move |c: &mut Config| c.bar.set_shown(i, true))),
    };
    let menu = Act::Open(What::Menu(Menu::Widget(i)));
    let name = settings::island_name(i);
    let s = ui.spot(view, name, ROUND, act);
    s.role = Role::Toggle(on);
    s.alt = menu.clone();
    if last {
        s.detail = tr("At least one widget stays on the bar").into();
        s.tip = Some(s.detail.clone());
    }
    let more = a.cut_right(30.0);
    ui.icon_button(more.center(28.0, 26.0), g::MORE, tr("Options"), menu).detail = name.into();
    ui.text(name, a.inset(4.0, 0.0), 12.5, if on { 600 } else { 400 }, c.text);
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_core::edit::TextBox;

    fn state() -> State {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        State::new(Default::default(), look)
    }
    #[test]
    fn every_widget_stands_on_one_shelf() {
        let st = state();
        let mut all: Vec<Island> = SHELVES[2..].iter().flat_map(|s| found(&st, *s)).collect();
        assert_eq!(all.len(), Island::ALL.len());
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), Island::ALL.len());

        assert_eq!(found(&st, Shelf::All).len(), Island::ALL.len());
        assert!(found(&st, Shelf::OnBar).into_iter().all(|i| st.cfg.bar.shown(i)));
    }
    #[test]
    fn a_search_looks_on_every_shelf() {
        let mut st = state();
        st.drafts.insert(Field::Widgets, TextBox::new(" PROCESSOR "));
        assert_eq!(found(&st, Shelf::Accounts), [Island::Cpu]);
        st.drafts.insert(Field::Widgets, TextBox::new("no such widget"));
        assert!(found(&st, Shelf::All).is_empty());
    }
    #[test]
    fn accounts_have_a_sample_until_they_are_connected() {
        let mut st = state();
        assert!(!bar::connected(&st, Island::Ai) && !bar::connected(&st, Island::Github));
        assert!(bar::connected(&st, Island::Cpu));
        assert!(!bar::connected(&st, Island::Weather));

        let made = sample(&st);
        assert!(bar::connected(&made, Island::Ai));
        assert_eq!(made.github.len(), 7);
        assert!(bar::connected(&made, Island::Weather));
        assert!(!bar::connected(&st, Island::Battery) && bar::connected(&made, Island::Battery));
        assert!(!bar::connected(&st, Island::Brightness) && bar::connected(&made, Island::Brightness));
        assert!(!bar::connected(&st, Island::Player) && bar::connected(&made, Island::Player));
        assert!(!bar::connected(&st, Island::Currency) && bar::connected(&made, Island::Currency));
        assert!(!bar::connected(&st, Island::Coin) && bar::connected(&made, Island::Coin));
        assert!(!bar::connected(&st, Island::Leetcode) && bar::connected(&made, Island::Leetcode));
        for i in [Island::Claude, Island::Chatgpt, Island::Inbox].into_iter().chain(smooth_core::services::Service::ALL.map(|s| s.island())) {
            assert!(!bar::connected(&st, i) && bar::connected(&made, i), "{i:?}");
        }
        st.cfg.feeds.github = "ada".into();
        assert!(bar::connected(&st, Island::Github));
    }
}
