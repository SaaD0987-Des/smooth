//! The clocks, the date, the progress of a period and the weather on the bar.
use super::bar::{degrees, percent, sky_glyph, Flow};
use super::widgets::sky_name;
use crate::state::State;
use crate::ui::{g, Ui};
use smooth_core::color::Color;
use smooth_core::config::{City, ClockLook, DateLook, Island, Period, ProgressLook, WeatherLook, WorldLook};
use smooth_core::date::{minutes, Date};
use smooth_core::i18n::{capital, long_date, month, tr, weekday, weekday_short};
use smooth_core::{rect, Rect};
use smooth_platform::util;
use std::f32::consts::TAU;

/// The strokes of the digits 0 to 9, one bit for each: top, upper right, lower right, bottom, lower left, upper left, middle.
const STROKES: [u8; 10] = [0x3f, 0x06, 0x5b, 0x4f, 0x66, 0x6d, 0x7d, 0x07, 0x7f, 0x6f];

pub(super) fn paint(f: &mut Flow, st: &State, i: Island) {
    match i {
        Island::Clock => clock(f, st),
        Island::World => world(f, st),
        Island::Date => date(f, st),
        Island::Progress => progress(f, st),
        Island::Weather => weather(f, st),
        _ => {}
    }
}

/// What one of them says, in words.
pub(super) fn detail(st: &State, i: Island) -> String {
    let w = &st.cfg.widgets;
    match i {
        Island::Clock => format!("{}, {}", long_date(st.today()), st.clock(minutes(st.now))),
        Island::World => w.cities.iter().map(|c| format!("{} {}", tr(c.name()), time_in(st, *c))).collect::<Vec<_>>().join(", "),
        Island::Date => long_date(st.today()),
        Island::Progress => format!("{} {}", period_name(w.period), percent(w.period.gone(st.now))),
        Island::Weather => st.weather.as_ref().map_or(String::new(), |w| format!("{}, {}", degrees(st, w.temp), sky_name(w.sky))),
        _ => String::new(),
    }
}

/// Whether it has only hands to tell the time with, so that it says it in words when pointed at.
pub(super) fn wordless(st: &State, i: Island) -> bool {
    let w = &st.cfg.widgets;
    i == Island::Clock && w.clock == ClockLook::Analog || i == Island::World && w.world == WorldLook::Faces
}

/// The local time of a city, in step with the clock here. Nothing where Windows does not know its time zone.
fn elsewhere(st: &State, city: City) -> Option<i64> {
    let utc = util::now();
    Some(st.now + util::zone_time(utc, city.zone())? - util::to_local(utc))
}
fn time_in(st: &State, city: City) -> String {
    elsewhere(st, city).map_or(String::from("–"), |at| st.clock(minutes(at)))
}
fn period_name(p: Period) -> &'static str {
    match p {
        Period::Day => tr("Day"),
        Period::Month => tr("Month"),
        Period::Year => tr("Year"),
    }
}
fn short(d: Date) -> String {
    format!("{} {}", weekday_short(d.weekday()), d.d)
}

/// How high something is drawn that would like to be this high: a low bar has less room.
pub(super) fn fit(f: &Flow, want: f32) -> f32 {
    (want * f.k).min(f.h - 6.0)
}

/// Hours, minutes and, if they are wanted, seconds, with two digits each; then AM or PM where there are twelve hours.
fn digits(st: &State, now: i64, seconds: bool) -> (Vec<String>, &'static str) {
    let (h, m, s) = (minutes(now) / 60, minutes(now) % 60, now.rem_euclid(60));
    let (hour, half) = if st.h24() { (h, "") } else { ((h + 11) % 12 + 1, if h < 12 { "AM" } else { "PM" }) };
    let mut v = vec![format!("{hour:02}"), format!("{m:02}")];
    if seconds {
        v.push(format!("{s:02}"));
    }
    (v, half)
}

fn clock(f: &mut Flow, st: &State) {
    let (c, w) = (f.c, &st.cfg.widgets);
    let (v, half) = digits(st, st.now, w.clock_seconds);
    match w.clock {
        ClockLook::Digital => {
            let text = v.join(":");
            let like = if w.clock_seconds { "20:00:00" } else { "20:00" };
            f.sized(text.strip_prefix('0').unwrap_or(&text), like, 15.0, 600, c.text);
        }
        ClockLook::Flip => {
            let size = fit(f, 28.0);
            for (n, two) in v.iter().enumerate() {
                f.gap(if n > 0 { 4.0 } else { 0.0 });
                f.add(size * 0.9, |ui, r| flap(ui, r.center(size * 0.9, size), two));
            }
        }
        ClockLook::Analog => {
            let size = fit(f, 30.0);
            f.add(size, |ui, r| face(ui, r.center(size, size), st.now, w.clock_seconds));
        }
        ClockLook::Segments => {
            let size = fit(f, 22.0);
            for (n, two) in v.iter().enumerate() {
                if n > 0 {
                    f.add(size * 0.34, |ui, r| {
                        for y in [-0.17, 0.17] {
                            ui.p.circle(r.cx(), r.cy() + y * size, size * 0.07, c.text);
                        }
                    });
                }
                for b in two.bytes() {
                    f.add(size * 0.62, |ui, r| seven(ui, r.center(size * 0.5, size), b - b'0'));
                }
            }
        }
    }
    if !half.is_empty() && w.clock != ClockLook::Analog {
        f.gap(5.0);
        f.text(half, 11.0, 600, c.dim);
    }
    if w.clock_date {
        f.gap(9.0);
        f.text(&short(st.today()), 12.5, 400, c.dim);
    }
}

/// A card with two digits, split across the middle.
fn flap(ui: &Ui, r: Rect, two: &str) {
    ui.p.fill(r, r.h * 0.2, ui.c.track);
    ui.center(two, r, r.h * 0.62, 600, ui.c.text);
    ui.p.fill(rect(r.x, r.cy() - 0.5, r.w, 1.0), 0.0, Color::BLACK.alpha(0.45));
}

/// A clock with hands.
fn face(ui: &Ui, r: Rect, now: i64, seconds: bool) {
    let c = ui.c;
    let (x, y, q) = (r.cx(), r.cy(), r.h / 2.0);
    ui.p.circle(x, y, q, c.track);
    for n in 0..4 {
        let (sin, cos) = (n as f32 / 4.0 * TAU).sin_cos();
        ui.p.circle(x + sin * q * 0.84, y - cos * q * 0.84, q * 0.06, c.dim);
    }
    let hand = |turn: f32, long: f32, width: f32, col: Color| {
        let (sin, cos) = (turn * TAU).sin_cos();
        ui.p.line((x, y), (x + sin * q * long, y - cos * q * long), q * width, col);
    };
    let t = now.rem_euclid(43_200) as f32;
    hand(t / 43_200.0, 0.48, 0.16, c.text);
    hand(t % 3600.0 / 3600.0, 0.74, 0.11, c.text);
    if seconds {
        hand(t % 60.0 / 60.0, 0.8, 0.06, c.accent);
    }
    ui.p.circle(x, y, q * 0.11, c.accent);
}

/// One digit out of seven strokes. Those that are not lit can still be made out.
fn seven(ui: &Ui, r: Rect, digit: u8) {
    let c = ui.c;
    let t = r.h * 0.13;
    let (half, right) = ((r.h - t) / 2.0, r.right() - t);
    let across = |y: f32| rect(r.x + t * 0.6, y, r.w - t * 1.2, t);
    let down = |x: f32, y: f32| rect(x, y + t * 0.6, t, half - t * 0.2);
    let all = [across(r.y), down(right, r.y), down(right, r.y + half), across(r.y + half * 2.0), down(r.x, r.y + half), down(r.x, r.y), across(r.y + half)];
    for (n, stroke) in all.into_iter().enumerate() {
        let lit = STROKES[digit as usize % 10] >> n & 1 == 1;
        ui.p.fill(stroke, t / 2.0, if lit { c.text } else { c.text.alpha(0.08) });
    }
}

fn world(f: &mut Flow, st: &State) {
    let (c, w) = (f.c, &st.cfg.widgets);
    for (n, city) in w.cities.iter().enumerate() {
        f.gap(if n > 0 { 13.0 } else { 0.0 });
        match (w.world, elsewhere(st, *city)) {
            (WorldLook::Faces, Some(at)) => {
                let size = fit(f, 26.0);
                f.add(size, |ui, r| face(ui, r.center(size, size), at, false));
                f.gap(6.0);
                f.text(tr(city.name()), 12.5, 400, c.text);
            }
            _ => {
                f.text(tr(city.name()), 12.5, 400, c.dim);
                f.gap(6.0);
                f.sized(&time_in(st, *city), &st.clock(20 * 60), 13.0, 600, c.text);
            }
        }
    }
}

fn date(f: &mut Flow, st: &State) {
    let (c, day) = (f.c, st.today());
    match st.cfg.widgets.date {
        DateLook::Page => {
            let size = fit(f, 30.0);
            f.add(size, |ui, r| page(ui, r.center(size, size), day));
            f.gap(8.0);
            f.text(&capital(weekday(day.weekday())), 13.0, 600, c.text);
            f.gap(5.0);
            f.text(month(day.m), 12.5, 400, c.dim);
        }
        DateLook::Today => {
            f.text(&short(day), 13.0, 400, c.dim);
            f.gap(8.0);
            f.sized(&st.clock(minutes(st.now)), &st.clock(20 * 60), 13.5, 600, c.text);
            if let Some(w) = &st.weather {
                f.gap(9.0);
                f.text(sky_glyph(w.sky, w.day), 14.0, 400, c.text);
                f.gap(5.0);
                f.text(&degrees(st, w.temp), 13.0, 600, c.text);
            }
        }
        DateLook::Whole => f.text(&capital(&long_date(day)), 13.0, 600, c.text),
        DateLook::Week => {
            let first = day.week_start(st.cfg.general.week_starts_monday);
            let size = fit(f, 32.0);
            for n in 0..7 {
                f.add(size * 0.8, |ui, r| cell(ui, r.center(size * 0.74, size), first.add(n), day));
            }
        }
    }
}

/// A page of a calendar.
fn page(ui: &Ui, r: Rect, day: Date) {
    let c = ui.c;
    ui.p.fill(r, r.h * 0.2, c.track);
    ui.p.fill(rect(r.x, r.y, r.w, r.h * 0.24), r.h * 0.12, c.accent);
    ui.center(&day.d.to_string(), rect(r.x, r.y + r.h * 0.24, r.w, r.h * 0.74), r.h * 0.5, 600, c.text);
}

/// One day of the week.
fn cell(ui: &Ui, r: Rect, d: Date, today: Date) {
    let c = ui.c;
    let (mut name, mut number) = (c.faint, c.text);
    if d == today {
        ui.p.fill(r, r.h * 0.24, c.accent);
        (name, number) = (c.on_accent, c.on_accent);
    }
    // A low bar has no room for both.
    if r.h < 24.0 {
        return ui.center(&d.d.to_string(), r, r.h * 0.6, 600, number);
    }
    let letters = weekday_short(d.weekday()).trim_end_matches('.');
    ui.center(letters, rect(r.x - 2.0, r.y + r.h * 0.08, r.w + 4.0, r.h * 0.36), r.h * 0.28, 400, name);
    ui.center(&d.d.to_string(), rect(r.x, r.y + r.h * 0.43, r.w, r.h * 0.5), r.h * 0.4, 600, number);
}

fn progress(f: &mut Flow, st: &State) {
    let (c, k, w) = (f.c, f.k, &st.cfg.widgets);
    let v = w.period.gone(st.now);
    match w.progress {
        ProgressLook::Line => {
            f.text(period_name(w.period), 12.5, 400, c.dim);
            f.gap(8.0);
            f.add(72.0 * k, |ui, r| {
                let line = r.center(r.w, 6.0 * k);
                ui.p.fill(line, line.h / 2.0, c.track);
                ui.p.fill(rect(line.x, line.y, (line.w * v).max(line.h), line.h), line.h / 2.0, c.accent);
            });
            f.gap(8.0);
        }
        ProgressLook::Ring => {
            let size = fit(f, 24.0);
            f.add(size, |ui, r| ui.p.ring(r.cx(), r.cy(), size * 0.45, size * 0.1, v, c.accent, c.track));
            f.gap(8.0);
            f.text(period_name(w.period), 12.5, 400, c.dim);
            f.gap(6.0);
        }
        ProgressLook::Dots => {
            f.text(period_name(w.period), 12.5, 400, c.dim);
            f.gap(7.0);
            let on = (v * 10.0).round() as usize;
            for n in 0..10 {
                f.add(7.5 * k, |ui, r| ui.p.circle(r.cx(), r.cy(), 2.6 * k, if n < on { c.accent } else { c.track }));
            }
            f.gap(7.0);
        }
    }
    f.sized(&percent(v), "88%", 13.0, 600, c.text);
}

fn weather(f: &mut Flow, st: &State) {
    let c = f.c;
    let Some(w) = &st.weather else {
        f.icon(g::PLACE, 14.0, c.dim);
        f.gap(7.0);
        return f.text(tr("Weather"), 12.5, 400, c.dim);
    };
    match (st.cfg.widgets.weather, w.sun) {
        (WeatherLook::Hours, _) if w.hours.len() > 1 => {
            for (n, (h, t, sky, _)) in w.hours.iter().skip(1).take(4).enumerate() {
                f.gap(if n > 0 { 12.0 } else { 0.0 });
                f.text(&st.clock(*h as i64 * 60), 12.0, 400, c.dim);
                f.gap(4.0);
                f.text(sky_glyph(*sky, (6..21).contains(h)), 14.0, 400, c.text);
                f.gap(4.0);
                f.text(&degrees(st, *t), 13.0, 600, c.text);
            }
        }
        (WeatherLook::Days, _) if w.days.len() > 1 => {
            for (n, (d, low, high, sky)) in w.days.iter().skip(1).take(3).enumerate() {
                f.gap(if n > 0 { 12.0 } else { 0.0 });
                f.text(weekday_short(d.weekday()), 12.0, 400, c.dim);
                f.gap(4.0);
                f.text(sky_glyph(*sky, true), 14.0, 400, c.text);
                f.gap(4.0);
                f.text(&degrees(st, *high), 13.0, 600, c.text);
                f.gap(4.0);
                f.text(&degrees(st, *low), 12.0, 400, c.dim);
            }
        }
        (WeatherLook::Sun, Some((up, down))) => {
            f.icon(g::SUN, 14.0, c.warn);
            f.gap(5.0);
            f.text(&st.clock(up as i64), 13.0, 600, c.text);
            f.gap(12.0);
            f.icon(g::MOON, 14.0, c.dim);
            f.gap(5.0);
            f.text(&st.clock(down as i64), 13.0, 600, c.text);
        }
        (look, _) => {
            f.text(sky_glyph(w.sky, w.day), 15.0, 400, c.text);
            f.gap(6.0);
            f.text(&degrees(st, w.temp), 13.5, 600, c.text);
            let more = match look {
                WeatherLook::Words => vec![sky_name(w.sky).to_string()],
                WeatherLook::Details => vec![
                    format!("{} {}", tr("Feels like"), degrees(st, w.feels)),
                    format!("{} {:.0} {}", tr("Wind"), w.wind, tr("km/h")),
                    format!("{} {}", tr("Humidity"), smooth_core::i18n::percent(w.humidity.round())),
                ],
                _ => vec![],
            };
            for words in &more {
                f.gap(9.0);
                f.text(words, 12.5, 400, c.dim);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{Act, Part};
    use crate::ui::Ctx;
    use crate::views::{bar, options};
    use smooth_compose::Gfx;
    use smooth_core::config::Clock;
    use smooth_core::feeds::{Sky, Weather};

    fn state() -> State {
        let look = util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        State::new(Default::default(), look)
    }
    #[test]
    fn hours_of_both_kinds() {
        let mut st = state();
        let day = Date::new(2026, 5, 14);
        let at = |st: &State, m: i64, seconds| {
            let (v, half) = digits(st, day.at(m) + 7, seconds);
            v.join(":") + half
        };
        st.cfg.general.clock = Clock::H24;
        assert_eq!([at(&st, 0, false), at(&st, 16 * 60 + 29, true)], ["00:00", "16:29:07"]);
        st.cfg.general.clock = Clock::H12;
        assert_eq!([at(&st, 0, false), at(&st, 12 * 60, false), at(&st, 16 * 60 + 29, true)], ["12:00AM", "12:00PM", "04:29:07PM"]);
    }
    #[test]
    fn every_look_has_something_to_show() {
        let (mut st, sh) = (state(), Gfx::fonts().unwrap());
        let ctx = Ctx { apps: 0, monitor: 0, w: 1920.0, h: 1080.0 };
        let day = Date::new(2026, 5, 14);
        let known = Weather {
            temp: 17.0,
            feels: 15.0,
            wind: 14.0,
            humidity: 62.0,
            sky: Sky::Partly,
            day: true,
            hours: vec![(16, 17.0, Sky::Rain, 40.0); 8],
            days: vec![(day, 6.0, 17.0, Sky::Clear); 5],
            sun: Some((292, 1221)),
        };
        // Before there is any weather, and with it.
        for w in [None, Some(known)] {
            st.weather = w;
            for i in [Island::Clock, Island::World, Island::Date, Island::Progress, Island::Weather] {
                let all = options::choices(&st, i, Part::Look);
                assert!(all.len() > 1, "{i:?}");
                for look in all {
                    let Act::Set(set) = look.act else { panic!("not a setting") };
                    set(&mut st.cfg);
                    let (w, h) = bar::size(&st, &sh, ctx, i);
                    assert!(w > 40.0 && h > 0.0, "{i:?} {}", look.label);
                }
            }
        }
    }
}
