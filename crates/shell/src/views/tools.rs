//! The files, the recycle bin, the search, the screenshot, the coin and LeetCode, on the bar.
use super::bar::Flow;
use super::daily::{amount, key, nothing};
use super::faces::fit;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::{CoinLook, Island, RecentLook, ThemeLook};
use smooth_core::i18n::tr;
use smooth_core::rect;

pub const ALL: [Island; 6] = [Island::Recent, Island::Bin, Island::Search, Island::Capture, Island::Coin, Island::Leetcode];

pub(super) fn paint(f: &mut Flow, st: &State, i: Island) {
    match i {
        Island::Recent => recent(f, st),
        Island::Bin => bin(f, st),
        Island::Search => search(f, st),
        Island::Capture => capture(f, st),
        Island::Coin => coin(f, st),
        Island::Leetcode => leetcode(f, st),
        _ => super::accounts::paint(f, st, i),
    }
}

/// What one of them says, in words.
pub(super) fn detail(st: &State, i: Island) -> String {
    match i {
        Island::Search => tr("Search apps, files and the web").into(),
        Island::Capture => tr("Screenshot").into(),
        Island::Coin => format!("{} / USDT · {}", st.cfg.widgets.coin.code(), tr("Prices by Binance")),
        Island::Leetcode => st.leet.map_or(String::from("LeetCode"), |l| format!("{} {}, {} {}, {} {}, {} {}", tr("Easy"), l.easy, tr("Medium"), l.medium, tr("Hard"), l.hard, tr("Streak"), l.streak)),
        _ => super::accounts::detail(st, i),
    }
}

/// Where a click on the coin leads.
pub(super) fn market(st: &State) -> Act {
    Act::Url(format!("https://www.binance.com/en/trade/{}_USDT", st.cfg.widgets.coin.code()))
}
/// The profile, or the settings where its name is missing.
pub(super) fn profile(st: &State) -> Act {
    match st.cfg.feeds.leetcode.as_str() {
        "" => Act::Open(What::Settings(Page::Feeds)),
        user => Act::Url(format!("https://leetcode.com/u/{user}/")),
    }
}

fn recent(f: &mut Flow, st: &State) {
    if st.recent.is_empty() {
        return nothing(f, g::FILE, tr("No recent files"));
    }
    let (k, size) = (f.k, fit(f, 28.0));
    let names = st.cfg.widgets.recent == RecentLook::Names;
    let (most, gap) = if names { (2, 9.0) } else { (5, 3.0) };
    for (n, (name, path)) in st.recent.iter().take(most).enumerate() {
        f.gap(if n > 0 { gap } else { 0.0 });
        let words = if names { f.wide(name, 12.5, 400, 130.0) + 4.0 } else { 0.0 };
        f.add(size + words, |ui, r| {
            let i = rect(r.x, r.cy() - size / 2.0, size, size);
            ui.picture(&IconRef::File(path.clone()), i.center(size * 0.74, size * 0.74));
            if names {
                ui.text(name, rect(i.right() + 2.0, r.y, words - 2.0, r.h), 12.5 * k, 400, ui.c.text);
            }
            let s = ui.spot(rect(r.x, i.y, r.w, size), name, 8.0, Act::Url(path.clone()));
            s.alt = Act::Open(What::Menu(Menu::File(path.clone())));
            s.tip = (!names).then(|| name.clone());
        });
    }
}

fn bin(f: &mut Flow, st: &State) {
    let c = f.c;
    key(f, g::DELETE, tr("Recycle bin"), Act::Url("shell:RecycleBinFolder".into()));
    f.gap(4.0);
    match st.bin {
        None => f.text("–", 13.0, 600, c.dim),
        Some((0, _)) => f.text(tr("Nothing in it"), 12.5, 400, c.dim),
        Some((n, _)) if st.cfg.widgets.bin == ThemeLook::Icon => f.text(&n.to_string(), 13.0, 600, c.text),
        Some((n, size)) => {
            f.text(&n.to_string(), 13.0, 600, c.text);
            f.gap(6.0);
            f.text(&bytes(size), 12.5, 400, c.dim);
            f.gap(4.0);
            key(f, g::CLOSE, tr("Empty the bin"), Act::EmptyBin);
        }
    }
}

fn search(f: &mut Flow, st: &State) {
    let (c, k) = (f.c, f.k);
    if st.cfg.widgets.search == ThemeLook::Icon {
        return f.icon(g::SEARCH, 17.0, c.text);
    }
    let size = fit(f, 28.0);
    f.add(150.0 * k, |ui, r| {
        let r = r.center(r.w, size);
        ui.p.fill(r, size / 2.0, c.track);
        ui.p.icon(g::SEARCH, rect(r.x + 8.0 * k, r.y, 16.0 * k, r.h), 13.0 * k, c.dim);
        ui.text(tr("Search"), rect(r.x + 32.0 * k, r.y, r.w - 40.0 * k, r.h), 12.5 * k, 400, c.dim);
    });
}

fn capture(f: &mut Flow, st: &State) {
    let c = f.c;
    f.icon(g::CAMERA, 17.0, c.text);
    if st.cfg.widgets.capture == ThemeLook::Full {
        f.gap(7.0);
        f.text(tr("Screenshot"), 13.0, 600, c.text);
    }
}

fn coin(f: &mut Flow, st: &State) {
    let (c, w) = (f.c, &st.cfg.widgets);
    f.text(w.coin.code(), 12.5, 600, c.dim);
    f.gap(7.0);
    let Some((_, day)) = st.coin.as_ref().filter(|d| d.0 == w.coin) else { return f.text("–", 13.0, 600, c.dim) };
    let col = if day.change < 0.0 { c.bad } else { c.good };
    f.text(&amount(day.price), 13.0, 600, c.text);
    f.gap(7.0);
    let words = format!("{:+.1}", day.change * 100.0);
    let words = if smooth_core::i18n::decimal_comma() { words.replace('.', ",") } else { words };
    f.text(&smooth_core::i18n::percent(words), 12.5, 600, col);
    if w.coin_look == CoinLook::Full {
        f.gap(9.0);
        let size = fit(f, 20.0);
        f.add(64.0 * f.k, |ui, r| ui.p.chart(r.center(r.w, size), &day.line, 1.6, col, true));
    }
}

fn leetcode(f: &mut Flow, st: &State) {
    let c = f.c;
    let Some(l) = st.leet else { return nothing(f, g::CODE, "LeetCode") };
    f.icon(g::CODE, 14.0, c.dim);
    f.gap(8.0);
    f.text(&l.solved.to_string(), 13.0, 600, c.text);
    f.gap(5.0);
    f.text(tr("solved"), 12.5, 400, c.dim);
    f.gap(9.0);
    f.icon(g::BOLT, 13.0, if l.streak > 0 { c.accent } else { c.faint });
    f.gap(3.0);
    f.text(&l.streak.to_string(), 13.0, 600, c.text);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::views::{bar, options};
    use smooth_compose::Gfx;
    use smooth_core::feeds::{CoinDay, Leet};

    #[test]
    fn file_widgets_have_something_to_show() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let (mut st, sh) = (State::new(Default::default(), look), Gfx::fonts().unwrap());
        let ctx = Ctx { apps: 0, monitor: 1, w: 1920.0, h: 1080.0 };
        // Before anything is known, and after.
        for known in [false, true] {
            if known {
                st.recent = vec![("letter.txt".into(), r"C:\letter.txt".into())];
                st.bin = Some((3, 5 << 20));
                st.coin = Some((st.cfg.widgets.coin, CoinDay { price: 1234.5, change: -0.02, line: vec![0.0, 1.0] }));
                st.leet = Some(Leet { solved: 7, easy: 5, medium: 0, hard: 2, streak: 3 });
            }
            for i in ALL {
                assert!(bar::size(&st, &sh, ctx, i).0 > 30.0, "{i:?}");
                for choice in options::choices(&st, i, Part::Look) {
                    let Act::Set(set) = choice.act else { panic!("not a setting") };
                    let was = st.cfg.clone();
                    set(&mut st.cfg);
                    assert!(bar::size(&st, &sh, ctx, i).0 > 30.0, "{i:?} {}", choice.label);
                    st.cfg = was;
                }
            }
        }
        assert_eq!(detail(&st, Island::Leetcode), "Easy 5, Medium 0, Hard 2, Streak 3");
    }

    #[test]
    fn a_profile_needs_a_name() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        assert!(matches!(profile(&st), Act::Open(What::Settings(Page::Feeds))));
        st.cfg.feeds.leetcode = "ada".into();
        assert!(matches!(profile(&st), Act::Url(u) if u == "https://leetcode.com/u/ada/"));
    }
}
