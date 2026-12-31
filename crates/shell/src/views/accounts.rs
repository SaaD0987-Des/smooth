//! The limits of Claude and ChatGPT, and what waits on GitHub, on the bar.
use super::bar::{limit, load_color, load_track, percent, utc, Flow};
use super::daily::nothing;
use super::widgets::window_name;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::{Island, PlanLook, ThemeLook};
use smooth_core::i18n::{span, tr};
use smooth_core::services::{self, Amount, Reading, Service};
use smooth_core::usage::{Plan, Window};

pub const ALL: [Island; 3] = [Island::Claude, Island::Chatgpt, Island::Inbox];

pub(super) fn paint(f: &mut Flow, st: &State, i: Island) {
    match i {
        Island::Claude => plan(f, st, i, "Claude", st.cfg.widgets.claude),
        Island::Chatgpt => plan(f, st, i, "ChatGPT", st.cfg.widgets.chatgpt),
        Island::Inbox => inbox(f, st),
        _ => service(f, st, i),
    }
}

/// The plan a widget is about, if its limits are known.
pub(super) fn plan_of(st: &State, i: Island) -> Option<&Plan> {
    // The limits of a ChatGPT plan are those Codex tells.
    let id = if i == Island::Claude { "claude" } else { "codex" };
    st.accounts.iter().find(|p| p.id == id)
}
/// The limits on everything, or else the first ones there are.
fn limits(p: &Plan) -> Vec<&Window> {
    let whole: Vec<&Window> = p.windows.iter().filter(|w| w.label.is_empty()).take(2).collect();
    if whole.is_empty() {
        p.windows.iter().take(2).collect()
    } else {
        whole
    }
}

/// What one of them says, in words.
pub(super) fn detail(st: &State, i: Island) -> String {
    let now = utc(st);
    let one = |w: &Window| {
        let w = w.current(now);
        let s = format!("{} {}", window_name(&w), limit(&st.cfg.ai, w.used));
        if w.resets_at > now {
            format!("{s}, {}", tr("resets in {}").replace("{}", &span(w.resets_at - now)))
        } else {
            s
        }
    };
    match i {
        Island::Claude | Island::Chatgpt => plan_of(st, i).map_or(String::new(), |p| limits(p).into_iter().map(one).collect::<Vec<_>>().join(" · ")),
        Island::Inbox => match &st.hub {
            Hub::On(n) => {
                let part = |s: &'static str, v: String| tr(s).replace("{}", &v);
                [part("Unread on GitHub: {}", unread(n.unread)), part("Open pull requests: {}", n.pulls.to_string()), part("Stars: {}", n.stars.to_string())].join(" · ")
            }
            _ => String::new(),
        },
        _ => reading(st, i).map_or(String::new(), |r| {
            let s = format!("{}: {}", super::settings::island_sub(i), total(&r));
            match (i, r.extra) {
                (Island::Linear, Some(n)) => format!("{s} · {}", tr("In progress: {}").replace("{}", &grouped(n))),
                (Island::Resend, Some(n)) => format!("{s} · {}", tr("Arrived: {}").replace("{}", &grouped(n))),
                _ => s,
            }
        }),
    }
}

/// Where a click leads: to more about it, or to where it is connected.
pub(super) fn target(st: &State, i: Island) -> Act {
    match i {
        Island::Inbox if matches!(st.hub, Hub::On(_)) => Act::Url("https://github.com/notifications".into()),
        Island::Claude | Island::Chatgpt if plan_of(st, i).is_some() => Act::Toggle(What::Widget(Island::Ai)),
        Island::Opencode => Act::Url("https://opencode.ai".into()),
        _ => match Service::of(i).filter(|_| reading(st, i).is_some()) {
            Some(s) => Act::Url(s.home().into()),
            None => Act::Open(What::Settings(Page::Feeds)),
        },
    }
}

/// What a service has said last, if it is connected.
fn said(st: &State, s: Service) -> Option<&Reading> {
    match st.ties.get(&s)? {
        Tie::On(r) => Some(r),
        _ => None,
    }
}
/// The number a widget shows, if it is known.
pub(super) fn reading(st: &State, i: Island) -> Option<Reading> {
    match i {
        Island::Opencode => st.opencode.clone(),
        Island::Revenue => {
            let shops: Vec<&Reading> = Service::ALL.into_iter().filter(|s| s.sells()).filter_map(|s| said(st, s)).collect();
            services::together(&shops, st.rates.as_ref())
        }
        _ => said(st, Service::of(i)?).cloned(),
    }
}
/// `12,400`.
fn grouped(n: u64) -> String {
    let s = n.to_string();
    let mark = if smooth_core::i18n::decimal_comma() { '.' } else { ',' };
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(mark);
        }
        out.push(c);
    }
    out
}
/// Without the small change where it is a lot.
fn money(v: f64, code: &str) -> String {
    let (sign, v) = (if v < 0.0 { "−" } else { "" }, v.abs());
    let n = if v >= 1000.0 { grouped(v.round() as u64) } else { format!("{v:.2}") };
    let n = if v < 1000.0 && smooth_core::i18n::decimal_comma() { n.replace('.', ",") } else { n };
    match code {
        "USD" => format!("{sign}${n}"),
        "EUR" => format!("{sign}€{n}"),
        "GBP" => format!("{sign}£{n}"),
        "" => n,
        _ => format!("{sign}{code} {n}"),
    }
}
/// The number itself, with a plus where there is more than was counted.
fn total(r: &Reading) -> String {
    let s = match &r.amount {
        Amount::Money(v, code) => money(*v, code),
        Amount::Count(n) => grouped(*n),
    };
    if r.more {
        s + "+"
    } else {
        s
    }
}
fn service(f: &mut Flow, st: &State, i: Island) {
    let name = super::settings::island_name(i);
    let Some(r) = reading(st, i) else { return nothing(f, if i == Island::Opencode { g::CODE } else { g::KEY }, name) };
    let c = f.c;
    f.text(name, 12.5, 400, c.dim);
    f.gap(8.0);
    f.text(&total(&r), 13.0, 600, c.text);
    if st.cfg.widgets.bare.contains(&i) {
        return;
    }
    if let Some(n) = r.extra {
        f.gap(9.0);
        f.icon(if i == Island::Linear { g::PLAY } else { g::CHECK }, 12.0, c.accent);
        f.gap(3.0);
        f.text(&grouped(n), 13.0, 600, c.text);
    }
    if r.line.len() > 1 {
        let most = r.line.iter().copied().fold(0.0, f32::max).max(f32::MIN_POSITIVE);
        let line: Vec<f32> = r.line.iter().map(|v| (v / most).clamp(0.0, 1.0)).collect();
        let size = super::faces::fit(f, 20.0);
        f.gap(9.0);
        f.add(56.0 * f.k, |ui, r| ui.p.chart(r.center(r.w, size), &line, 1.6, c.accent, true));
    }
}

/// GitHub tells about 50 at once.
fn unread(n: u32) -> String {
    if n >= 50 {
        "50+".into()
    } else {
        n.to_string()
    }
}

fn plan(f: &mut Flow, st: &State, i: Island, name: &str, look: PlanLook) {
    let Some(p) = plan_of(st, i) else { return nothing(f, g::BOLT, name) };
    let (c, k, now) = (f.c, f.k, utc(st));
    if look != PlanLook::Rings {
        f.text(name, 12.5, 400, c.dim);
        f.gap(9.0);
    }
    for (n, w) in limits(p).into_iter().enumerate() {
        let w = w.current(now);
        let v = w.used / 100.0;
        let shown = st.cfg.ai.shown(v);
        f.gap(if n > 0 { 11.0 } else { 0.0 });
        f.add(20.0 * k, |ui, r| ui.p.ring(r.cx(), r.cy(), 8.5 * k, 3.0 * k, shown, load_color(&c, v), load_track(&c, v)));
        if look == PlanLook::Rings {
            continue;
        }
        f.gap(6.0);
        f.sized(&percent(shown), "88%", 13.0, 600, c.text);
        if look == PlanLook::Full && w.resets_at > now {
            f.gap(5.0);
            f.text(&span(w.resets_at - now), 12.0, 400, c.dim);
        }
    }
}

fn inbox(f: &mut Flow, st: &State) {
    let c = f.c;
    let Hub::On(n) = &st.hub else { return nothing(f, g::CODE, "GitHub") };
    f.icon(g::BELL, 15.0, if n.unread > 0 { c.accent } else { c.dim });
    f.gap(6.0);
    f.text(&unread(n.unread), 13.0, 600, c.text);
    if st.cfg.widgets.inbox == ThemeLook::Icon {
        return;
    }
    for (sign, v) in [("PR", n.pulls), ("★", n.stars)] {
        f.gap(11.0);
        f.text(sign, 12.0, 400, c.dim);
        f.gap(4.0);
        f.text(&v.to_string(), 13.0, 600, c.text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::views::{bar, options};
    use smooth_compose::Gfx;
    use smooth_core::feeds::Inbox;

    fn state() -> State {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        State::new(Default::default(), look)
    }
    fn connected() -> State {
        let mut st = state();
        let window = |length| Window { label: String::new(), used: 40.0, resets_at: 0, length };
        let plan = |id: &str| Plan { id: id.into(), name: id.into(), maker: id.into(), windows: vec![window(5 * 3600), window(7 * 86_400)], seen: 0, spare: 0 };
        st.accounts = vec![plan("claude"), plan("codex")];
        st.hub = Hub::On(Inbox { login: "ada".into(), unread: 50, pulls: 2, stars: 8 });
        st
    }
    #[test]
    fn account_widgets_have_something_to_show() {
        let sh = Gfx::fonts().unwrap();
        let ctx = Ctx { apps: 0, monitor: 1, w: 1920.0, h: 1080.0 };
        for mut st in [state(), connected()] {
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
        assert_eq!(detail(&connected(), Island::Inbox), "Unread on GitHub: 50+ · Open pull requests: 2 · Stars: 8");
    }
    #[test]
    fn service_widgets_have_something_to_show() {
        let sh = Gfx::fonts().unwrap();
        let ctx = Ctx { apps: 0, monitor: 1, w: 1920.0, h: 1080.0 };
        let mut st = state();
        for s in Service::ALL {
            let i = s.island();
            assert!(bar::size(&st, &sh, ctx, i).0 > 30.0, "{i:?}");
            assert!(matches!(target(&st, i), Act::Open(What::Settings(Page::Feeds))), "{i:?}");
            st.ties.insert(s, Tie::On(s.sample()));
            let full = bar::size(&st, &sh, ctx, i).0;
            assert!(!detail(&st, i).is_empty() && matches!(target(&st, i), Act::Url(_)), "{i:?}");
            st.cfg.widgets.set_bare(i, true);
            assert!(bar::size(&st, &sh, ctx, i).0 <= full, "{i:?}");
        }
    }
    #[test]
    fn the_total_is_of_the_shops_only() {
        let mut st = state();
        assert_eq!((reading(&st, Island::Revenue), reading(&st, Island::Opencode)), (None, None));
        st.ties.insert(Service::Deepseek, Tie::On(Service::Deepseek.sample()));
        assert_eq!(reading(&st, Island::Revenue), None);
        st.ties.insert(Service::Stripe, Tie::On(Service::Stripe.sample()));
        st.ties.insert(Service::Paddle, Tie::On(Service::Paddle.sample()));
        assert_eq!(total(&reading(&st, Island::Revenue).unwrap()), "$5,192");
        st.opencode = Some(Reading { amount: Amount::Count(1500), more: false, extra: None, line: vec![] });
        assert!(detail(&st, Island::Opencode).ends_with(": 1,500"));
    }
    #[test]
    fn numbers_are_easy_to_read() {
        assert_eq!((grouped(999), grouped(12_400), grouped(1_000_000)), ("999".into(), "12,400".into(), "1,000,000".into()));
        assert_eq!((money(4280.4, "USD"), money(-3.5, "EUR"), money(12.0, "PKR"), money(0.0, "")), ("$4,280".into(), "−€3.50".into(), "PKR 12.00".into(), "0.00".into()));
        assert_eq!(total(&Reading { amount: Amount::Count(500), more: true, extra: None, line: vec![] }), "500+");
    }
    #[test]
    fn a_click_leads_to_the_settings_until_it_is_connected() {
        let (off, on) = (state(), connected());
        for i in ALL {
            assert!(matches!(target(&off, i), Act::Open(What::Settings(Page::Feeds))), "{i:?}");
            assert!(!matches!(target(&on, i), Act::Open(_)), "{i:?}");
        }
    }
}
