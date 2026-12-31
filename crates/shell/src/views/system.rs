//! The battery, the hungriest apps, the switches and the other small things of the system on the bar.
use super::bar::{battery_glyph, percent, volume_glyph, Flow};
use super::faces::fit;
use crate::state::*;
use crate::ui::*;
use smooth_core::color::{Color, Palette};
use smooth_core::config::{BatteryLook, BatteryWords, BellLook, Island, LanguageLook, Switch, ThemeLook, TopLook};
use smooth_core::i18n::{span, tr};
use smooth_core::{rect, Rect};
use smooth_platform::power::Battery;
use std::f32::consts::TAU;
use std::rc::Rc;

pub(super) fn paint(f: &mut Flow, st: &State, ctx: Ctx, i: Island) {
    match i {
        Island::Battery => battery(f, st),
        Island::TopCpu => top(f, st, false),
        Island::TopMemory => top(f, st, true),
        Island::Switches => switches(f, st),
        Island::Brightness => brightness(f, st, ctx),
        Island::Theme => theme(f, st),
        Island::Notifications => bell(f, st),
        Island::Language => language(f, st),
        Island::Keyboard => f.icon(g::KEYBOARD, 18.0, f.c.text),
        _ => super::daily::paint(f, st, i),
    }
}

/// What one of them says, in words.
pub(super) fn detail(st: &State, i: Island) -> String {
    match i {
        Island::Battery => st.battery.as_ref().map_or(tr("No battery").to_string(), |b| {
            let more = match b.minutes {
                _ if b.charging => tr("Charging").to_string(),
                _ if b.plugged => tr("Plugged in").to_string(),
                Some(m) => tr("{} left").replace("{}", &span(m as i64 * 60)),
                None => tr("On battery").to_string(),
            };
            format!("{}, {more}", smooth_core::i18n::percent(b.percent))
        }),
        Island::TopCpu => st.top.iter().take(3).map(|p| format!("{} {}", st.app_name(&p.exe), percent(p.cpu))).collect::<Vec<_>>().join(", "),
        Island::TopMemory => st.top_memory.iter().take(3).map(|p| format!("{} {}", st.app_name(&p.exe), bytes(p.memory))).collect::<Vec<_>>().join(", "),
        Island::Theme => theme_name(st).into(),
        Island::Language => st.keyboard.clone(),
        _ => String::new(),
    }
}

/// Whether it leaves something out that it says when pointed at.
pub(super) fn wordless(st: &State, i: Island) -> bool {
    let w = &st.cfg.widgets;
    match i {
        Island::Battery => w.battery_words == BatteryWords::Nothing,
        Island::TopCpu => w.top_cpu == TopLook::Icons,
        Island::TopMemory => w.top_memory == TopLook::Icons,
        Island::Theme => w.theme == ThemeLook::Icon,
        Island::Language => w.language == LanguageLook::Short,
        _ => false,
    }
}

pub(super) fn switch_name(s: Switch) -> &'static str {
    match s {
        Switch::Wifi => tr("Wi-Fi"),
        Switch::Bluetooth => "Bluetooth",
        Switch::Sound => tr("Sound"),
        Switch::Quiet => tr("Do not disturb"),
    }
}
fn theme_name(st: &State) -> &'static str {
    if st.look.dark {
        tr("Dark")
    } else {
        tr("Light")
    }
}

fn charge_color(c: &Palette, b: &Battery) -> Color {
    if b.plugged {
        c.good
    } else if b.percent <= 10 {
        c.bad
    } else if b.percent <= 20 {
        c.warn
    } else {
        c.accent
    }
}

fn battery(f: &mut Flow, st: &State) {
    let (c, w) = (f.c, &st.cfg.widgets);
    let Some(b) = &st.battery else {
        f.icon(g::BATTERY[10], 17.0, c.dim);
        f.gap(7.0);
        return f.text(tr("No battery"), 12.5, 400, c.dim);
    };
    let (v, col) = (b.percent as f32 / 100.0, charge_color(&c, b));
    match w.battery {
        BatteryLook::Fill => {
            let size = fit(f, 16.0);
            f.add(size * 2.1, |ui, r| case(ui, r.center(size * 2.1, size), v, col));
        }
        BatteryLook::Ring => {
            let size = fit(f, 26.0);
            f.add(size, |ui, r| {
                ui.p.ring(r.cx(), r.cy(), size * 0.45, size * 0.1, v, col, c.track);
                ui.p.icon(if b.plugged { g::BOLT } else { battery_glyph(b) }, r, size * 0.46, c.dim);
            });
        }
        BatteryLook::Cells => {
            let size = fit(f, 18.0);
            let on = (v * 12.0).ceil() as usize;
            for n in 0..12 {
                f.add(size * 0.3, |ui, r| ui.p.fill(r.center(size * 0.2, size), size * 0.08, if n < on { col } else { c.track }));
            }
        }
        BatteryLook::Dots => {
            let step = fit(f, 20.0) / 3.0;
            let on = (v * 30.0).round() as usize;
            for n in 0..10 {
                f.add(step, |ui, r| {
                    // Each column fills from below.
                    for row in 0..3 {
                        let lit = n * 3 + row < on;
                        ui.p.circle(r.cx(), r.cy() + (1.0 - row as f32) * step, step * 0.34, if lit { col } else { c.track });
                    }
                });
            }
        }
        BatteryLook::Gauge => {
            let size = fit(f, 24.0);
            f.add(size * 1.7, |ui, r| needle(ui, r.center(size * 1.7, size), v, col));
        }
    }
    let words = match (w.battery_words, b.minutes.filter(|_| !b.plugged)) {
        (BatteryWords::Nothing, _) => return,
        (BatteryWords::Time, Some(m)) => span(m as i64 * 60),
        _ => smooth_core::i18n::percent(b.percent),
    };
    f.gap(8.0);
    f.sized(&words, "88%", 13.0, 600, c.text);
}

/// A battery lying down, filled as far as it is charged.
fn case(ui: &Ui, r: Rect, v: f32, col: Color) {
    let c = ui.c;
    let body = rect(r.x, r.y, r.w - r.h * 0.22, r.h);
    ui.p.stroke(body, r.h * 0.3, 1.4, c.dim);
    ui.p.fill(rect(body.right() + 1.0, r.cy() - r.h * 0.18, r.h * 0.14, r.h * 0.36), r.h * 0.07, c.dim);
    let room = body.inset(3.0, 3.0);
    ui.p.fill(rect(room.x, room.y, (room.w * v).max(2.0), room.h), r.h * 0.16, col);
}

/// A gauge with a hand, empty on the left and full on the right.
fn needle(ui: &Ui, r: Rect, v: f32, col: Color) {
    // From twelve o'clock, in parts of a turn.
    const END: f32 = 0.22;
    let c = ui.c;
    let (x, y, q) = (r.cx(), r.bottom() - r.h * 0.1, r.h * 0.76);
    let at = END * (2.0 * v - 1.0);
    ui.p.arc(x, y, q, r.h * 0.12, -END, END, c.track);
    ui.p.arc(x, y, q, r.h * 0.12, -END, at, col);
    let (sin, cos) = (at * TAU).sin_cos();
    ui.p.line((x, y), (x + sin * q * 0.72, y - cos * q * 0.72), r.h * 0.08, c.text);
    ui.p.circle(x, y, r.h * 0.09, c.text);
}

/// The three apps that work the hardest, or take the most memory.
fn top(f: &mut Flow, st: &State, memory: bool) {
    let (c, k, w) = (f.c, f.k, &st.cfg.widgets);
    let (list, look) = if memory { (&st.top_memory, w.top_memory) } else { (&st.top, w.top_cpu) };
    if list.is_empty() {
        f.icon(if memory { g::MEMORY } else { g::CPU }, 15.0, c.dim);
        f.gap(7.0);
        return f.text(if memory { tr("Top memory") } else { tr("Top CPU") }, 12.5, 400, c.dim);
    }
    for (n, p) in list.iter().take(3).enumerate() {
        f.gap(if n > 0 { 10.0 } else { 0.0 });
        f.add(20.0 * k, |ui, r| ui.picture(&IconRef::App(p.exe.clone()), r.center(20.0 * k, 20.0 * k)));
        if look == TopLook::Numbers {
            f.gap(5.0);
            let (words, like) = if memory { (bytes(p.memory), "888 MB") } else { (percent(p.cpu), "88%") };
            f.sized(&words, like, 12.5, 600, c.text);
        }
    }
}

/// A round switch. `None`: this computer has no such thing.
pub(super) fn switch(ui: &mut Ui, r: Rect, glyph: char, label: &str, on: Option<bool>, act: Act) {
    let c = ui.c;
    let lit = on == Some(true);
    ui.p.fill(r, r.h / 2.0, if lit { c.accent } else { c.track });
    let col = match on {
        Some(true) => c.on_accent,
        Some(false) => c.text,
        None => c.faint,
    };
    ui.p.icon(glyph, r, r.h * 0.48, col);
    let tip = if on.is_some() { label.to_string() } else { format!("{label}: {}", tr("Not available")) };
    let s = ui.spot(r, label, r.h / 2.0, if on.is_some() { act } else { Act::None });
    s.role = Role::Toggle(lit);
    s.tip = Some(tip);
}
fn quiet(st: &State) -> (char, Option<bool>, Act) {
    (g::MOON, Some(st.cfg.alerts.do_not_disturb), Act::Set(Rc::new(|c| c.alerts.do_not_disturb ^= true)))
}

fn switches(f: &mut Flow, st: &State) {
    let size = fit(f, 30.0);
    for (n, s) in st.cfg.widgets.switches.iter().enumerate() {
        f.gap(if n > 0 { 5.0 } else { 0.0 });
        let (glyph, on, act) = match s {
            Switch::Wifi => (g::WIFI[4], st.net.wifi, Act::Wifi(st.net.wifi != Some(true))),
            Switch::Bluetooth => (g::BLUETOOTH, st.net.bluetooth, Act::Bluetooth(st.net.bluetooth != Some(true))),
            Switch::Sound => (volume_glyph(st), Some(!st.sound.muted), Act::Mute),
            Switch::Quiet => quiet(st),
        };
        f.add(size, |ui, r| switch(ui, r.center(size, size), glyph, switch_name(*s), on, act));
    }
}

fn brightness(f: &mut Flow, st: &State, ctx: Ctx) {
    let c = f.c;
    let Some(s) = st.screens.iter().find(|s| s.monitor == ctx.monitor) else {
        f.icon(g::SUN, 15.0, c.dim);
        f.gap(7.0);
        return f.text(tr("Not available"), 12.5, 400, c.dim);
    };
    // Thinner than this the pointer would treat it as another kind of slider.
    let size = fit(f, 28.0).max(26.5);
    f.add(130.0 * f.k, |ui, r| ui.slider(r.center(r.w, size), s.level, Some(g::SUN), tr("Brightness"), Slide::Brightness(s.monitor)));
    f.gap(8.0);
    f.sized(&percent(s.level), "100%", 12.5, 600, c.text);
}

fn theme(f: &mut Flow, st: &State) {
    let c = f.c;
    f.icon(if st.look.dark { g::MOON } else { g::SUN }, 16.0, c.text);
    if st.cfg.widgets.theme == ThemeLook::Full {
        f.gap(7.0);
        f.text(theme_name(st), 13.0, 600, c.text);
    }
}

fn bell(f: &mut Flow, st: &State) {
    let (c, look) = (f.c, st.cfg.widgets.bell);
    let size = fit(f, 30.0);
    if look != BellLook::Quiet {
        let n = st.unread();
        // Without them in the home panel there is only the switch that brings them back.
        let act = if st.cfg.home.notifications { Act::HomeTab(Tab::Notes) } else { Act::Open(What::Settings(Page::Home)) };
        f.add(size, |ui, r| {
            let r = r.center(size, size);
            ui.p.icon(g::BELL, r, size * 0.52, if n > 0 { c.text } else { c.dim });
            if n > 0 {
                let q = rect(r.cx() + size * 0.02, r.y, size * 0.46, size * 0.46);
                ui.p.fill(q, q.h / 2.0, c.accent);
                let words = if n > 9 { "9+".to_string() } else { n.to_string() };
                ui.center(&words, q.inset(-3.0, 0.0), size * 0.3, 600, c.on_accent);
            }
            let s = ui.spot(r, tr("Notifications"), r.h / 2.0, act);
            s.detail = n.to_string();
            s.tip = Some(format!("{}: {n}", tr("Notifications")));
        });
    }
    if look == BellLook::Both {
        f.gap(5.0);
    }
    if look != BellLook::Bell {
        let (glyph, on, act) = quiet(st);
        f.add(size, |ui, r| switch(ui, r.center(size, size), glyph, switch_name(Switch::Quiet), on, act));
    }
}

fn language(f: &mut Flow, st: &State) {
    let c = f.c;
    f.icon(g::KEYBOARD, 16.0, c.dim);
    f.gap(7.0);
    let words = match st.cfg.widgets.language {
        _ if st.keyboard.is_empty() => "–".to_string(),
        LanguageLook::Short => st.keyboard.split('-').next().unwrap_or("").to_uppercase(),
        LanguageLook::Whole => st.keyboard.clone(),
    };
    f.text(&words, 13.0, 600, c.text);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::views::{bar, options};
    use smooth_compose::Gfx;
    use smooth_platform::power::Screen;
    use smooth_platform::stats::Process;

    #[test]
    fn system_widgets_have_something_to_show() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let (mut st, sh) = (State::new(Default::default(), look), Gfx::fonts().unwrap());
        let ctx = Ctx { apps: 0, monitor: 1, w: 1920.0, h: 1080.0 };
        // On a computer with nothing of the kind, and on one with everything.
        for full in [false, true] {
            if full {
                st.battery = Some(Battery { percent: 78, charging: false, plugged: false, saver: false, minutes: Some(312) });
                st.screens = vec![Screen { monitor: 1, level: 0.7 }];
                st.top = vec![Process { exe: r"C:\a.exe".into(), cpu: 0.2, memory: 900 << 20 }];
                st.top_memory = st.top.clone();
                st.keyboard = "en-US".into();
            }
            for i in [Island::Battery, Island::TopCpu, Island::TopMemory, Island::Switches, Island::Brightness, Island::Theme, Island::Notifications, Island::Language, Island::Keyboard] {
                assert!(bar::size(&st, &sh, ctx, i).0 > 30.0, "{i:?}");
                for choice in options::choices(&st, i, Part::Look) {
                    let Act::Set(set) = choice.act else { panic!("not a setting") };
                    set(&mut st.cfg);
                    assert!(bar::size(&st, &sh, ctx, i).0 > 30.0, "{i:?} {}", choice.label);
                }
            }
        }
    }
    #[test]
    fn the_battery_says_how_long_it_lasts() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        assert_eq!(detail(&st, Island::Battery), "No battery");
        st.battery = Some(Battery { percent: 78, charging: false, plugged: false, saver: false, minutes: Some(312) });
        assert_eq!(detail(&st, Island::Battery), "78%, 5h 12m left");
    }
}
