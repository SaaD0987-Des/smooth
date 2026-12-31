//! The limits of Claude and ChatGPT, and what waits on GitHub, on the bar.
use super::bar::{limit, load_color, load_track, percent, utc, Flow};
use super::daily::nothing;
use super::widgets::window_name;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::{Island, PlanLook, ThemeLook};
use smooth_core::i18n::{span, tr};
use smooth_core::usage::{Plan, Window};

pub const ALL: [Island; 3] = [Island::Claude, Island::Chatgpt, Island::Inbox];

pub(super) fn paint(f: &mut Flow, st: &State, i: Island) {
    match i {
        Island::Claude => plan(f, st, i, "Claude", st.cfg.widgets.claude),
        Island::Chatgpt => plan(f, st, i, "ChatGPT", st.cfg.widgets.chatgpt),
        Island::Inbox => inbox(f, st),
        _ => {}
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
        _ => String::new(),
    }
}

/// Where a click leads: to more about it, or to where it is connected.
pub(super) fn target(st: &State, i: Island) -> Act {
    match i {
        Island::Inbox if matches!(st.hub, Hub::On(_)) => Act::Url("https://github.com/notifications".into()),
        Island::Claude | Island::Chatgpt if plan_of(st, i).is_some() => Act::Toggle(What::Widget(Island::Ai)),
        _ => Act::Open(What::Settings(Page::Feeds)),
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
    fn a_click_leads_to_the_settings_until_it_is_connected() {
        let (off, on) = (state(), connected());
        for i in ALL {
            assert!(matches!(target(&off, i), Act::Open(What::Settings(Page::Feeds))), "{i:?}");
            assert!(!matches!(target(&on, i), Act::Open(_)), "{i:?}");
        }
    }
}
