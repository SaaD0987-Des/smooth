//! The song, the sound, the timers, the list, the note and what else belongs to a day, on the bar.
use super::bar::{music_color, percent, volume_glyph, Flow};
use super::faces::fit;
use super::system::switch;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::{AgendaLook, Island, PlayerLook, VolumeLook};
use smooth_core::date::{countdown, minutes, Date};
use smooth_core::feeds::exchange;
use smooth_core::i18n::{span, tr, weekday_short};
use smooth_core::rect;
use smooth_platform::media::{Cmd, Track};
use smooth_platform::notify::Note;
use std::rc::Rc;

pub const ALL: [Island; 12] = [
    Island::Player,
    Island::Volume,
    Island::Microphone,
    Island::Timer,
    Island::Focus,
    Island::Stopwatch,
    Island::Todo,
    Island::Note,
    Island::Agenda,
    Island::DayLine,
    Island::Whatsapp,
    Island::Currency,
];

pub(super) fn paint(f: &mut Flow, st: &State, i: Island) {
    match i {
        Island::Player => player(f, st),
        Island::Volume => volume(f, st),
        Island::Microphone => microphone(f, st),
        Island::Timer => timer(f, st),
        Island::Focus => focus(f, st),
        Island::Stopwatch => stopwatch(f, st),
        Island::Todo => todo(f, st),
        Island::Note => note(f, st),
        Island::Agenda => agenda(f, st),
        Island::DayLine => day_line(f, st),
        Island::Whatsapp => whatsapp(f, st),
        Island::Currency => currency(f, st),
        _ => super::tools::paint(f, st, i),
    }
}

/// What one of them says, in words.
pub(super) fn detail(st: &State, i: Island) -> String {
    match i {
        Island::Note => first_line(&st.note).into(),
        Island::Agenda => st.upcoming().map_or(String::new(), |(start, title)| format!("{title}, {}", when(st, start))),
        Island::DayLine => st.agenda(st.today()).iter().map(|e| e.2.as_str()).collect::<Vec<_>>().join(", "),
        Island::Whatsapp => messages(st).len().to_string(),
        Island::Currency => format!("1 {} = {} · {}", st.cfg.widgets.money_from.code(), worth(st), tr("Rates by ExchangeRate-API")),
        _ => super::tools::detail(st, i),
    }
}
/// Whether it says more when pointed at.
pub(super) fn wordless(i: Island) -> bool {
    let tools = matches!(i, Island::Search | Island::Capture | Island::Coin | Island::Leetcode | Island::Claude | Island::Chatgpt | Island::Inbox);
    tools || smooth_core::services::Service::of(i).is_some() || matches!(i, Island::Agenda | Island::DayLine | Island::Currency)
}

/// A button that is only an icon.
pub(super) fn key(f: &mut Flow, glyph: char, label: &str, act: Act) {
    let size = fit(f, 26.0);
    f.add(size, |ui, r| {
        let s = ui.icon_button(r.center(size, size), glyph, label, act);
        s.tip = Some(label.into());
    });
}
/// A button with words on it.
fn button(f: &mut Flow, label: &str, main: bool, act: Act) {
    let (k, size) = (f.k, fit(f, 28.0));
    let w = f.wide(label, 12.5, 600, 200.0) + 20.0;
    f.add(w, |ui, r| {
        let (r, c) = (r.center(w, size), ui.c);
        ui.p.fill(r, size / 2.0, if main { c.accent } else { c.track });
        ui.center(label, r, 12.5 * k, 600, if main { c.on_accent } else { c.text });
        ui.spot(r, label, size / 2.0, act);
    });
}
/// Text that ends with dots where it gets too long, and does something when it is clicked.
fn link(f: &mut Flow, s: &str, most: f32, label: &str, act: Act) {
    let (c, k) = (f.c, f.k);
    let w = f.wide(s, 13.0, 600, most);
    f.add(w, |ui, r| {
        ui.text(s, r, 13.0 * k, 600, c.text);
        let q = ui.spot(rect(r.x - 4.0, 4.0, r.w + 8.0, r.h - 8.0), label, 9.0, act);
        q.detail = s.into();
    });
}
/// An icon and a few quiet words, where there is nothing to show.
pub(super) fn nothing(f: &mut Flow, glyph: char, words: &str) {
    let c = f.c;
    f.icon(glyph, 14.0, c.dim);
    f.gap(7.0);
    f.text(words, 12.5, 400, c.dim);
}

/// How far the song is, 0 to 1.
fn played(t: &Track) -> f32 {
    if t.duration > 0.0 {
        (t.now() / t.duration) as f32
    } else {
        0.0
    }
}
fn player(f: &mut Flow, st: &State) {
    let Some(t) = &st.track else { return nothing(f, g::PLAY, tr("Nothing is playing")) };
    let look = st.cfg.widgets.player;
    if look == PlayerLook::Round {
        return play(f, st, t, 30.0, true);
    }
    if look == PlayerLook::Full {
        let size = fit(f, 30.0);
        f.add(size, |ui, r| {
            let r = r.center(size, size);
            match &st.cover {
                Some(k) => ui.p.image(&k.1, r, size * 0.28, 1.0),
                None if t.app.is_empty() => ui.p.fill(r, size * 0.28, ui.c.track),
                None => ui.picture(&IconRef::App(t.app.clone()), r),
            }
            ui.spot(r, tr("Home"), size * 0.28, Act::Toggle(What::Home)).detail = t.title.clone();
        });
        f.gap(9.0);
    }
    if look == PlayerLook::Line {
        link(f, &t.title, 130.0, tr("Home"), Act::Toggle(What::Home));
        f.gap(10.0);
        let (tint, v) = (music_color(st), played(t));
        f.add(90.0 * f.k, |ui, r| {
            let line = r.center(r.w, 5.0);
            ui.p.fill(line, 2.5, ui.c.track);
            ui.p.fill(rect(line.x, line.y, (line.w * v).max(5.0), line.h), 2.5, tint);
        });
    } else {
        song(f, t);
    }
    f.gap(8.0);
    if look == PlayerLook::Full && t.can_prev {
        key(f, g::PREV, tr("Previous"), Act::Media(Cmd::Prev));
    }
    play(f, st, t, 26.0, false);
    if look != PlayerLook::Compact && t.can_next {
        key(f, g::NEXT, tr("Next"), Act::Media(Cmd::Next));
    }
}
/// The title, and who plays it below if the bar is high enough.
fn song(f: &mut Flow, t: &Track) {
    if t.artist.is_empty() || f.h < 34.0 {
        return link(f, &t.title, 170.0, tr("Home"), Act::Toggle(What::Home));
    }
    let (c, k) = (f.c, f.k);
    let w = f.wide(&t.title, 13.0, 600, 170.0).max(f.wide(&t.artist, 11.0, 400, 170.0));
    f.add(w, |ui, r| {
        ui.text(&t.title, rect(r.x, r.cy() - 16.0, r.w, 17.0), 13.0 * k, 600, c.text);
        ui.text(&t.artist, rect(r.x, r.cy(), r.w, 15.0), 11.0 * k, 400, c.dim);
        ui.spot(rect(r.x - 4.0, 4.0, r.w + 8.0, r.h - 8.0), tr("Home"), 9.0, Act::Toggle(What::Home)).detail = t.title.clone();
    });
}
/// The button that plays and pauses, with the way of the song around it or without.
fn play(f: &mut Flow, st: &State, t: &Track, want: f32, ring: bool) {
    let (size, tint, v) = (fit(f, want), music_color(st), played(t));
    let (glyph, label) = if t.playing { (g::PAUSE, tr("Pause")) } else { (g::PLAY, tr("Play")) };
    f.add(size, |ui, r| {
        let (r, c) = (r.center(size, size), ui.c);
        if ring {
            ui.p.ring(r.cx(), r.cy(), size * 0.45, size * 0.1, v, tint, c.track);
        } else {
            ui.p.circle(r.cx(), r.cy(), size / 2.0, c.track);
        }
        ui.p.icon(glyph, r, size * 0.4, c.text);
        let s = ui.spot(r, label, size / 2.0, Act::Media(Cmd::Toggle));
        s.detail = t.title.clone();
        s.tip = ring.then(|| t.title.clone());
    });
}

fn volume(f: &mut Flow, st: &State) {
    let (c, s) = (f.c, &st.sound);
    let v = if s.muted { 0.0 } else { s.volume };
    key(f, volume_glyph(st), if s.muted { tr("Unmute") } else { tr("Mute") }, Act::Mute);
    f.gap(5.0);
    // Thinner than this the pointer would treat it as another kind of slider.
    let size = fit(f, 28.0).max(26.5);
    f.add(110.0 * f.k, |ui, r| ui.slider(r.center(r.w, size), v, None, tr("Volume"), Slide::Volume));
    f.gap(8.0);
    f.sized(&percent(v), "100%", 12.5, 600, c.text);
    if st.cfg.widgets.volume == VolumeLook::Device {
        f.gap(10.0);
        let name = s.devices.iter().find(|d| d.id == s.device).map_or(tr("No output"), |d| d.name.as_str());
        link(f, name, 130.0, tr("Sound"), Act::Toggle(What::Quick(Quick::Sound)));
    }
}

fn microphone(f: &mut Flow, st: &State) {
    let size = fit(f, 30.0);
    let mic = st.sound.mic;
    f.add(size, |ui, r| {
        let r = r.center(size, size);
        switch(ui, r, g::MIC, tr("Microphone"), mic.map(|m| !m), Act::Mic);
        if mic == Some(true) {
            let q = size * 0.24;
            ui.p.line((r.cx() - q, r.cy() - q), (r.cx() + q, r.cy() + q), 1.8, ui.c.bad);
        }
    });
    f.gap(5.0);
    f.add(size, |ui, r| switch(ui, r.center(size, size), volume_glyph(st), tr("Sound"), Some(!st.sound.muted), Act::Mute));
}

/// The timer that runs, if there is one. There is only one, whatever has started it.
fn running(f: &mut Flow, st: &State) -> bool {
    let Some(t) = &st.timer else { return false };
    let c = f.c;
    let left = t.left().as_secs_f32();
    let size = fit(f, 24.0);
    f.add(size, |ui, r| {
        ui.p.ring(r.cx(), r.cy(), size * 0.45, size * 0.11, left / t.total.max(1) as f32, c.accent, c.track);
        ui.p.icon(if t.focus { g::FOCUS } else { g::TIMER }, r, size * 0.42, c.dim);
    });
    f.gap(8.0);
    f.sized(&countdown(left.ceil() as i64), &countdown(t.total), 14.0, 600, c.text);
    f.gap(5.0);
    if t.paused.is_some() {
        key(f, g::PLAY, tr("Resume"), Act::TimerPause);
    } else {
        key(f, g::PAUSE, tr("Pause"), Act::TimerPause);
    }
    key(f, g::CLOSE, tr("End"), Act::TimerStop);
    true
}
fn timer(f: &mut Flow, st: &State) {
    if running(f, st) {
        return;
    }
    let c = f.c;
    f.icon(g::TIMER, 15.0, c.dim);
    f.gap(3.0);
    for n in [5, 15, 30] {
        f.gap(5.0);
        button(f, &format!("{n} {}", tr("min")), false, Act::Timer(n * 60));
    }
}
fn focus(f: &mut Flow, st: &State) {
    let (c, k) = (f.c, f.k);
    if !running(f, st) {
        if st.rest {
            button(f, &format!("{} {}", tr("Break"), st.break_minutes()), true, Act::Break);
            f.gap(4.0);
            key(f, g::NEXT, tr("Skip the break"), Act::Focus);
        } else {
            button(f, &format!("{} {}", tr("Focus"), st.cfg.home.focus_minutes), true, Act::Focus);
        }
    }
    f.gap(8.0);
    // The rounds until the long break. While that is due, all four of them.
    let on = if st.rest && st.break_minutes() > 5 { 4 } else { st.rounds % 4 };
    for n in 0..4 {
        f.add(9.0 * k, |ui, r| ui.p.circle(r.cx(), r.cy(), 2.8 * k, if n < on { c.accent } else { c.track }));
    }
}
fn stopwatch(f: &mut Flow, st: &State) {
    let (c, k, w) = (f.c, f.k, &st.watch);
    let time = countdown(w.gone().as_secs() as i64);
    let wide = f.wide("88:88", 14.0, 600, 120.0).max(f.wide(&time, 14.0, 600, 120.0));
    f.add(wide, |ui, r| {
        ui.text(&time, r, 14.0 * k, 600, c.text);
        ui.spot(rect(r.x - 4.0, 4.0, r.w + 8.0, r.h - 8.0), tr("Stopwatch"), 9.0, Act::Toggle(What::Widget(Island::Stopwatch)));
    });
    f.gap(5.0);
    if w.since.is_some() {
        key(f, g::PAUSE, tr("Pause"), Act::Watch(WatchKey::Flip));
        key(f, g::ADD, tr("Lap"), Act::Watch(WatchKey::Lap));
    } else {
        key(f, g::PLAY, tr("Play"), Act::Watch(WatchKey::Flip));
        if !w.gone().is_zero() {
            key(f, g::RESTART, tr("Reset"), Act::Watch(WatchKey::Reset));
        }
    }
}

fn todo(f: &mut Flow, st: &State) {
    let c = f.c;
    let (done, all) = (st.todos.iter().filter(|t| t.done).count(), st.todos.len());
    let next = st.todos.iter().position(|t| !t.done);
    let size = fit(f, 22.0);
    f.add(size, |ui, r| {
        let r = r.center(size, size);
        ui.p.ring(r.cx(), r.cy(), size * 0.43, size * 0.12, done as f32 / all.max(1) as f32, c.accent, c.track);
        if let Some(i) = next {
            let s = ui.spot(r, &st.todos[i].text, size / 2.0, Act::TodoDone(i));
            s.role = Role::Toggle(false);
            s.tip = Some(tr("Tick it off").into());
        } else if all > 0 {
            ui.p.icon(g::CHECK, r, size * 0.45, c.accent);
        }
    });
    f.gap(8.0);
    let words = match next {
        Some(i) => st.todos[i].text.as_str(),
        None if all > 0 => tr("All done"),
        None => tr("Add a to-do"),
    };
    // Without the list in the home panel there is only the switch that brings it back.
    let act = if st.cfg.home.todo { Act::HomeTab(Tab::Todo) } else { Act::Open(What::Settings(Page::Home)) };
    link(f, words, 180.0, tr("To do"), act);
    if all > 0 {
        f.gap(8.0);
        f.text(&format!("{done}/{all}"), 12.0, 400, c.dim);
    }
}

fn first_line(s: &str) -> &str {
    s.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("")
}
fn note(f: &mut Flow, st: &State) {
    let (c, k) = (f.c, f.k);
    let line = first_line(&st.note);
    if line.is_empty() {
        return nothing(f, g::EDIT, tr("Write a note"));
    }
    f.icon(g::EDIT, 14.0, c.dim);
    f.gap(7.0);
    let w = f.wide(line, 13.0, 400, 190.0);
    f.add(w, |ui, r| ui.text(line, r, 13.0 * k, 400, c.text));
}

/// When something is, as it was chosen to be said.
fn when(st: &State, start: i64) -> String {
    let (left, day, time) = (start - st.now, Date::of(start), st.clock(minutes(start)));
    match st.cfg.widgets.agenda {
        AgendaLook::Soon if left <= 0 => tr("now").into(),
        AgendaLook::Soon if left < 86_400 => tr("in {}").replace("{}", &span(left)),
        _ if day == st.today() => time,
        _ => format!("{} {time}", weekday_short(day.weekday())),
    }
}
fn agenda(f: &mut Flow, st: &State) {
    let (c, k) = (f.c, f.k);
    let Some((start, title)) = st.upcoming() else { return nothing(f, g::CALENDAR, tr("Nothing planned")) };
    f.icon(g::CALENDAR, 15.0, c.accent);
    f.gap(7.0);
    let w = f.wide(title, 13.0, 600, 160.0);
    f.add(w, |ui, r| ui.text(title, r, 13.0 * k, 600, c.text));
    f.gap(7.0);
    f.text(&when(st, start), 12.5, 400, c.dim);
}
/// The day from midnight to midnight: the daylight, what is planned, and now.
fn day_line(f: &mut Flow, st: &State) {
    let (c, k) = (f.c, f.k);
    let from = st.today().at(0);
    let at = |t: i64| ((t - from) as f32 / 86_400.0).clamp(0.0, 1.0);
    let sun = st.weather.as_ref().and_then(|w| w.sun);
    let plans: Vec<(f32, f32)> = st.agenda(st.today()).iter().filter(|e| e.1 - e.0 < 86_400).map(|e| (at(e.0), at(e.1))).collect();
    let now = at(st.now);
    f.add(180.0 * k, |ui, r| {
        let line = r.center(r.w, 10.0 * k);
        let part = |a: f32, b: f32| rect(line.x + line.w * a, line.y, line.w * (b - a), line.h);
        ui.p.fill(line, line.h / 2.0, c.track);
        if let Some((up, down)) = sun {
            ui.p.fill(part(up as f32 / 1440.0, down as f32 / 1440.0), line.h / 2.0, c.warn.alpha(0.28));
        }
        for (a, b) in &plans {
            let q = part(*a, *b).inset(0.0, 2.0 * k);
            ui.p.fill(rect(q.x, q.y, q.w.max(4.0 * k), q.h), q.h / 2.0, c.accent);
        }
        ui.p.fill(rect(line.x + line.w * now - 1.0, line.y - 4.0 * k, 2.0, line.h + 8.0 * k), 1.0, c.text);
    });
    f.gap(8.0);
    f.sized(&st.clock(minutes(st.now)), &st.clock(20 * 60), 12.5, 600, c.text);
}

/// What Windows still shows from it, the newest first.
fn messages(st: &State) -> Vec<&Note> {
    let its = |s: &str| s.to_lowercase().contains("whatsapp");
    let mut all: Vec<&Note> = st.notes.iter().filter(|n| its(&n.aumid) || its(&n.app)).collect();
    all.sort_by_key(|n| std::cmp::Reverse(n.at));
    all
}
fn its_app(st: &State) -> Option<&str> {
    st.apps.iter().find(|a| a.name.to_lowercase().contains("whatsapp")).map(|a| a.id.as_str())
}
/// Its window, or nothing where it is not installed.
pub(super) fn open_whatsapp(st: &State) -> Act {
    its_app(st).map_or(Act::None, |id| Act::App(id.into()))
}
fn whatsapp(f: &mut Flow, st: &State) {
    let (c, k) = (f.c, f.k);
    let all = messages(st);
    match its_app(st) {
        Some(id) => f.add(20.0 * k, |ui, r| ui.picture(&IconRef::App(id.into()), r.center(20.0 * k, 20.0 * k))),
        None => f.icon(g::BELL, 15.0, c.dim),
    }
    f.gap(8.0);
    let Some(last) = all.first() else { return f.text("WhatsApp", 12.5, 400, c.dim) };
    f.text(&all.len().to_string(), 13.0, 600, c.text);
    f.gap(6.0);
    let w = f.wide(&last.title, 12.5, 400, 120.0);
    f.add(w, |ui, r| ui.text(&last.title, r, 12.5 * k, 400, c.dim));
}

/// Fewer digits after the point the larger it is.
pub(super) fn amount(v: f64) -> String {
    let s = match v {
        v if v >= 100.0 => format!("{v:.1}"),
        v if v >= 1.0 => format!("{v:.2}"),
        _ => format!("{v:.4}"),
    };
    if smooth_core::i18n::decimal_comma() {
        s.replace('.', ",")
    } else {
        s
    }
}
/// What one unit is worth, in words.
fn worth(st: &State) -> String {
    let w = &st.cfg.widgets;
    let v = st.rates.as_ref().and_then(|r| exchange(r, w.money_from.code(), w.money_to.code()));
    format!("{} {}", v.map_or(String::from("–"), amount), w.money_to.code())
}
/// The other way round.
pub(super) fn swap() -> Act {
    Act::Set(Rc::new(|c| std::mem::swap(&mut c.widgets.money_from, &mut c.widgets.money_to)))
}
fn currency(f: &mut Flow, st: &State) {
    let c = f.c;
    f.text(&format!("1 {}", st.cfg.widgets.money_from.code()), 12.5, 400, c.dim);
    f.gap(7.0);
    f.text(&worth(st), 13.0, 600, c.text);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::views::{bar, options};
    use smooth_compose::Gfx;
    use smooth_core::store::Todo;
    use std::time::{Duration, Instant};

    fn state() -> State {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        State::new(Default::default(), look)
    }
    #[test]
    fn daily_widgets_have_something_to_show() {
        let (mut st, sh) = (state(), Gfx::fonts().unwrap());
        let ctx = Ctx { apps: 0, monitor: 1, w: 1920.0, h: 1080.0 };
        // On a quiet day, and on a busy one.
        for busy in [false, true] {
            if busy {
                st.track = Some(Track {
                    app: String::new(),
                    title: "Northern Lights".into(),
                    artist: "The Quiet Hours".into(),
                    cover: None,
                    playing: false,
                    position: 60.0,
                    duration: 120.0,
                    at: Instant::now(),
                    can_next: true,
                    can_prev: true,
                    can_seek: false,
                    sources: 1,
                });
                st.timer = Some(Timer { total: 600, ends: Instant::now() + Duration::from_secs(300), paused: None, focus: true });
                st.todos = vec![Todo { text: "Water the plants".into(), done: false, day: st.today() }];
                st.note = "\n  Buy milk\n".into();
                st.rates = Some([("USD", 1.0), ("EUR", 0.5)].map(|r| (r.0.to_string(), r.1)).into());
            }
            for i in ALL {
                assert!(bar::size(&st, &sh, ctx, i).0 > 30.0, "{i:?}");
                for choice in options::choices(&st, i, Part::Look) {
                    let Act::Set(set) = choice.act else { panic!("not a setting") };
                    let mut cfg = st.cfg.clone();
                    set(&mut cfg);
                    let was = std::mem::replace(&mut st.cfg, cfg);
                    assert!(bar::size(&st, &sh, ctx, i).0 > 30.0, "{i:?} {}", choice.label);
                    st.cfg = was;
                }
            }
        }
        assert_eq!(detail(&st, Island::Note), "Buy milk");
        assert_eq!(worth(&st), "0.5000 EUR");
        assert_eq!(played(st.track.as_ref().unwrap()), 0.5);
    }
    #[test]
    fn events_say_when_they_are() {
        let mut st = state();
        let d = Date::new(2026, 12, 24);
        st.now = d.at(14 * 60);
        assert_eq!((when(&st, d.at(15 * 60 + 30)), when(&st, d.at(13 * 60 + 58))), ("in 1h 30m".into(), "now".into()));
        assert_eq!(when(&st, d.add(2).at(9 * 60)), "Sat 9:00");
        st.cfg.widgets.agenda = AgendaLook::Time;
        assert_eq!(when(&st, d.at(15 * 60 + 30)), "15:30");
    }
}
