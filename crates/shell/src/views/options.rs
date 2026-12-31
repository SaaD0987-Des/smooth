//! What can be chosen about one widget. The right-click menu shows it, and only what works is in here.
use crate::state::*;
use crate::ui::g;
use smooth_core::config::*;
use smooth_core::i18n::tr;
use std::rc::Rc;

pub const PARTS: [Part; 5] = [Part::Look, Part::Size, Part::Show, Part::Click, Part::Move];

pub struct Choice {
    pub label: &'static str,
    /// It is what is chosen now.
    pub on: bool,
    pub act: Act,
    /// Said, but not offered: it would change nothing.
    pub off: bool,
}

pub fn name(i: Island, p: Part) -> &'static str {
    match (p, i) {
        (Part::Look, Island::Apps) => tr("App names"),
        (Part::Look, Island::Status) => tr("Clock"),
        (Part::Look, Island::Currency) => tr("From"),
        (Part::Show, Island::Currency) => tr("To"),
        (Part::Show, Island::Coin) => tr("Coin"),
        (Part::Look, _) => tr("Look"),
        (Part::Size, Island::Apps) => tr("App icon size"),
        (Part::Size, _) => tr("Size"),
        (Part::Show, Island::World) => tr("Cities"),
        (Part::Show, _) => tr("Show"),
        (Part::Click, _) => tr("A click opens"),
        (Part::Move, _) => tr("Move"),
    }
}
pub fn glyph(p: Part) -> char {
    match p {
        Part::Look => g::BRUSH,
        Part::Size => g::TEXT,
        Part::Show => g::TODO,
        Part::Click => g::LINK,
        Part::Move => g::PLACE,
    }
}

fn pick(label: &'static str, on: bool, f: impl Fn(&mut Config) + 'static) -> Choice {
    Choice { label, on, act: Act::Set(Rc::new(f)), off: false }
}
/// One of several.
fn radio<T: Copy + PartialEq + 'static>(now: T, all: &[(&'static str, T)], set: fn(&mut Config, T)) -> Vec<Choice> {
    all.iter().map(|&(label, v)| pick(label, now == v, move |c| set(c, v))).collect()
}

/// Where a click on a widget can go instead of its panel.
pub fn direct(st: &State, i: Island) -> Option<(&'static str, Act)> {
    let user = &st.cfg.feeds.github;
    let (label, to) = match i {
        Island::Memory | Island::Cpu | Island::TopCpu | Island::TopMemory => (tr("Task Manager"), "taskmgr.exe".to_string()),
        Island::Battery => (tr("Power settings"), "ms-settings:powersleep".to_string()),
        Island::Disk => (tr("Storage"), "ms-settings:storagesense".to_string()),
        Island::Network => (tr("Network settings"), "ms-settings:network-status".to_string()),
        Island::Wallpaper => (tr("Personalisation"), "ms-settings:personalization-background".to_string()),
        Island::Clock | Island::World | Island::Date | Island::Progress => (tr("Date and time"), "ms-settings:dateandtime".to_string()),
        Island::Github if !user.is_empty() => (tr("Open profile"), format!("https://github.com/{user}")),
        _ => return None,
    };
    Some((label, Act::Url(to)))
}

/// Nothing at all where there is nothing to choose.
pub fn choices(st: &State, i: Island, p: Part) -> Vec<Choice> {
    let (bar, w) = (&st.cfg.bar, &st.cfg.widgets);
    let gauge = [(tr("Everything"), GaugeLook::Full), (tr("Only the number"), GaugeLook::Number), (tr("Only the ring"), GaugeLook::Ring)];
    match (p, i) {
        (Part::Look, Island::Memory) => radio(w.memory, &gauge, |c, v| c.widgets.memory = v),
        (Part::Look, Island::Cpu) => radio(w.cpu, &gauge, |c, v| c.widgets.cpu = v),
        (Part::Look, Island::Disk) => radio(w.disk, &gauge, |c, v| c.widgets.disk = v),
        (Part::Look, Island::Network) => {
            let all = [(tr("Both"), NetworkLook::Both), (tr("Download"), NetworkLook::Download), (tr("Upload"), NetworkLook::Upload)];
            radio(w.network, &all, |c, v| c.widgets.network = v)
        }
        (Part::Look, Island::Github) => {
            let all = [(tr("Everything"), GithubLook::Full), (tr("Only the number"), GithubLook::Number), (tr("Only the week"), GithubLook::Week)];
            radio(w.github, &all, |c, v| c.widgets.github = v)
        }
        (Part::Look, Island::ScreenTime) => {
            let all = [(tr("Everything"), TimeLook::Full), (tr("Only the time"), TimeLook::Time)];

            radio(w.screen_time, &all, |c, v| c.widgets.screen_time = v)
        }
        (Part::Look, Island::Clock) => {
            let all = [(tr("Digital"), ClockLook::Digital), (tr("Flip"), ClockLook::Flip), (tr("Analog"), ClockLook::Analog), (tr("Segments"), ClockLook::Segments)];
            radio(w.clock, &all, |c, v| c.widgets.clock = v)
        }
        (Part::Look, Island::World) => {
            let all = [(tr("Clock faces"), WorldLook::Faces), (tr("Only digits"), WorldLook::Digits)];
            radio(w.world, &all, |c, v| c.widgets.world = v)
        }
        (Part::Look, Island::Date) => {
            let all = [(tr("Calendar page"), DateLook::Page), (tr("Time and weather"), DateLook::Today), (tr("Whole date"), DateLook::Whole), (tr("Whole week"), DateLook::Week)];
            radio(w.date, &all, |c, v| c.widgets.date = v)
        }
        (Part::Look, Island::Progress) => {
            let all = [(tr("Line"), ProgressLook::Line), (tr("Ring"), ProgressLook::Ring), (tr("Dots"), ProgressLook::Dots)];
            radio(w.progress, &all, |c, v| c.widgets.progress = v)
        }
        (Part::Look, Island::Weather) => {
            let all = [
                (tr("Now"), WeatherLook::Now),
                (tr("In words"), WeatherLook::Words),
                (tr("Details"), WeatherLook::Details),
                (tr("Next hours"), WeatherLook::Hours),
                (tr("Next days"), WeatherLook::Days),
                (tr("Sunrise and sunset"), WeatherLook::Sun),
            ];
            radio(w.weather, &all, |c, v| c.widgets.weather = v)
        }
        (Part::Look, Island::Battery) => {
            let all = [(tr("Battery"), BatteryLook::Fill), (tr("Ring"), BatteryLook::Ring), (tr("Cells"), BatteryLook::Cells), (tr("Dots"), BatteryLook::Dots), (tr("Gauge"), BatteryLook::Gauge)];
            radio(w.battery, &all, |c, v| c.widgets.battery = v)
        }
        (Part::Look, Island::TopCpu) => {
            let all = [(tr("Numbers"), TopLook::Numbers), (tr("Only icons"), TopLook::Icons)];
            radio(w.top_cpu, &all, |c, v| c.widgets.top_cpu = v)
        }
        (Part::Look, Island::TopMemory) => {
            let all = [(tr("Numbers"), TopLook::Numbers), (tr("Only icons"), TopLook::Icons)];
            radio(w.top_memory, &all, |c, v| c.widgets.top_memory = v)
        }
        (Part::Look, Island::Theme) => {
            let all = [(tr("Everything"), ThemeLook::Full), (tr("Only the icon"), ThemeLook::Icon)];
            radio(w.theme, &all, |c, v| c.widgets.theme = v)
        }
        (Part::Look, Island::Notifications) => {
            let all = [(tr("Both"), BellLook::Both), (tr("Only the bell"), BellLook::Bell), (tr("Only Do not disturb"), BellLook::Quiet)];
            radio(w.bell, &all, |c, v| c.widgets.bell = v)
        }
        (Part::Look, Island::Language) => {
            let all = [(tr("Short"), LanguageLook::Short), (tr("Whole"), LanguageLook::Whole)];
            radio(w.language, &all, |c, v| c.widgets.language = v)
        }
        (Part::Look, Island::Player) => {
            let all = [(tr("Everything"), PlayerLook::Full), (tr("Compact"), PlayerLook::Compact), (tr("Round button"), PlayerLook::Round), (tr("Line"), PlayerLook::Line)];
            radio(w.player, &all, |c, v| c.widgets.player = v)
        }
        (Part::Look, Island::Volume) => {
            let all = [(tr("Only the slider"), VolumeLook::Slider), (tr("With the device"), VolumeLook::Device)];
            radio(w.volume, &all, |c, v| c.widgets.volume = v)
        }
        (Part::Look, Island::Agenda) => {
            let all = [(tr("How soon"), AgendaLook::Soon), (tr("What time"), AgendaLook::Time)];
            radio(w.agenda, &all, |c, v| c.widgets.agenda = v)
        }
        (Part::Look, Island::Currency) => {
            let all: Vec<_> = Money::ALL.iter().map(|m| (m.code(), *m)).collect();
            radio(w.money_from, &all, |c, v| c.widgets.money_from = v)
        }
        (Part::Show, Island::Currency) => {
            let all: Vec<_> = Money::ALL.iter().map(|m| (m.code(), *m)).collect();
            radio(w.money_to, &all, |c, v| c.widgets.money_to = v)
        }
        (Part::Look, Island::Recent) => {
            let all = [(tr("Only icons"), RecentLook::Icons), (tr("With names"), RecentLook::Names)];
            radio(w.recent, &all, |c, v| c.widgets.recent = v)
        }
        (Part::Look, Island::Bin) => {
            let all = [(tr("Everything"), ThemeLook::Full), (tr("Only the number"), ThemeLook::Icon)];
            radio(w.bin, &all, |c, v| c.widgets.bin = v)
        }
        (Part::Look, Island::Search) => {
            let all = [(tr("Everything"), ThemeLook::Full), (tr("Only the icon"), ThemeLook::Icon)];
            radio(w.search, &all, |c, v| c.widgets.search = v)
        }
        (Part::Look, Island::Capture) => {
            let all = [(tr("Everything"), ThemeLook::Full), (tr("Only the icon"), ThemeLook::Icon)];
            radio(w.capture, &all, |c, v| c.widgets.capture = v)
        }
        (Part::Look, Island::Coin) => {
            let all = [(tr("With the line"), CoinLook::Full), (tr("Only the price"), CoinLook::Price)];
            radio(w.coin_look, &all, |c, v| c.widgets.coin_look = v)
        }
        (Part::Show, Island::Coin) => {
            let all: Vec<_> = Coin::ALL.iter().map(|x| (x.code(), *x)).collect();
            radio(w.coin, &all, |c, v| c.widgets.coin = v)
        }
        (Part::Look, Island::Claude) => {
            let all = [(tr("Everything"), PlanLook::Full), (tr("Numbers"), PlanLook::Numbers), (tr("Only rings"), PlanLook::Rings)];
            radio(w.claude, &all, |c, v| c.widgets.claude = v)
        }
        (Part::Look, Island::Chatgpt) => {
            let all = [(tr("Everything"), PlanLook::Full), (tr("Numbers"), PlanLook::Numbers), (tr("Only rings"), PlanLook::Rings)];
            radio(w.chatgpt, &all, |c, v| c.widgets.chatgpt = v)
        }
        (Part::Look, Island::Inbox) => {
            let all = [(tr("Everything"), ThemeLook::Full), (tr("Only the number"), ThemeLook::Icon)];
            radio(w.inbox, &all, |c, v| c.widgets.inbox = v)
        }
        (Part::Look, i) if smooth_core::services::Service::of(i).is_some() => {
            let bare = w.bare.contains(&i);
            vec![pick(tr("Everything"), !bare, move |c| c.widgets.set_bare(i, false)), pick(tr("Only the number"), bare, move |c| c.widgets.set_bare(i, true))]
        }
        (Part::Look, Island::Ai) => {
            let all = [(tr("Only rings"), Detail::Rings), (tr("Numbers"), Detail::Numbers), (tr("Names too"), Detail::Names)];
            radio(st.cfg.ai.detail, &all, |c, v| c.ai.detail = v)
        }
        (Part::Look, Island::Apps) => {
            let all = [(tr("Hover"), AppNames::Hover), (tr("Always"), AppNames::Always), (tr("Never"), AppNames::Never)];
            radio(bar.names(), &all, |c, v| c.bar.app_names = Some(v))
        }
        (Part::Look, Island::Status) => {
            let all = [(tr("Automatic"), Clock::Auto), (tr("24 h"), Clock::H24), (tr("12 h"), Clock::H12)];
            radio(st.cfg.general.clock, &all, |c, v| c.general.clock = v)
        }
        (Part::Size, Island::Apps) => {
            let all = [(tr("Small"), 20.0), (tr("Normal"), 26.0), (tr("Large"), 32.0)];

            radio(bar.icon_size, &all, |c, v| c.bar.icon_size = v)
        }
        (Part::Size, _) if i.sizable() => {
            let now = w.size(i);
            let all = [(tr("Small"), Size::Small), (tr("Normal"), Size::Normal), (tr("Large"), Size::Large)];
            all.into_iter().map(|(label, v)| pick(label, now == v, move |c| c.widgets.set_size(i, v))).collect()
        }
        (Part::Show, Island::Status) => vec![
            pick(tr("Show weather"), bar.show_weather, |c| c.bar.show_weather ^= true),
            pick(tr("Show date"), bar.show_date, |c| c.bar.show_date ^= true),
            pick(tr("Show seconds"), bar.clock_seconds, |c| c.bar.clock_seconds ^= true),
        ],
        (Part::Show, Island::Apps) => vec![
            pick(tr("Badges and attention glow"), bar.badges, |c| c.bar.badges ^= true),
            pick(tr("Window previews on hover"), bar.previews, |c| c.bar.previews ^= true),
            pick(tr("Magnify icons"), bar.magnify, |c| c.bar.magnify ^= true),
        ],
        (Part::Show, Island::Clock) => {
            let seconds = pick(tr("Show seconds"), w.clock_seconds, |c| c.widgets.clock_seconds ^= true);
            let date = pick(tr("Show date"), w.clock_date, |c| c.widgets.clock_date ^= true);
            vec![seconds, date]
        }
        (Part::Show, Island::World) => {
            // The last one cannot be taken away.
            let line = |city: City| Choice { off: w.cities == [city], ..pick(tr(city.name()), w.cities.contains(&city), move |c| c.widgets.toggle_city(city)) };
            City::ALL.iter().copied().map(line).collect()
        }
        (Part::Show, Island::Progress) => {
            let all = [(tr("Day"), Period::Day), (tr("Month"), Period::Month), (tr("Year"), Period::Year)];
            radio(w.period, &all, |c, v| c.widgets.period = v)
        }
        (Part::Show, Island::Battery) => {
            let all = [(tr("Percent"), BatteryWords::Percent), (tr("Time left"), BatteryWords::Time), (tr("Nothing"), BatteryWords::Nothing)];
            radio(w.battery_words, &all, |c, v| c.widgets.battery_words = v)
        }
        (Part::Show, Island::Switches) => {
            // The last one cannot be taken away.
            let line = |s: Switch| Choice { off: w.switches == [s], ..pick(super::system::switch_name(s), w.switches.contains(&s), move |c| c.widgets.toggle_switch(s)) };
            Switch::ALL.iter().copied().map(line).collect()
        }
        (Part::Show, Island::Disk) => {
            let all = [(tr("Free space"), DiskShows::Free), (tr("Activity"), DiskShows::Activity)];
            radio(bar.disk, &all, |c, v| c.bar.disk = v)
        }
        (Part::Show, Island::Ai) => {
            let all = [(tr("What is left"), Count::Left), (tr("What is used"), Count::Used)];
            radio(st.cfg.ai.count, &all, |c, v| c.ai.count = v)
        }
        (Part::Click, _) => {
            let Some((label, _)) = direct(st, i) else { return vec![] };
            let on = w.direct.contains(&i);
            vec![pick(tr("The panel here"), !on, move |c| c.widgets.set_direct(i, false)), pick(label, on, move |c| c.widgets.set_direct(i, true))]
        }
        (Part::Move, _) => {
            let row: Vec<Island> = bar.order.iter().copied().filter(|x| bar.shown(*x)).collect();

            let Some(at) = row.iter().position(|x| *x == i).filter(|_| row.len() > 1) else { return vec![] };
            let (first, last) = (at == 0, at + 1 == row.len());
            let all = [(tr("Left"), Shift::Left, first), (tr("Right"), Shift::Right, last), (tr("To the start"), Shift::Start, first), (tr("To the end"), Shift::End, last)];
            all.into_iter().map(|(label, to, off)| Choice { off, ..pick(label, false, move |c| c.bar.shift(i, to)) }).collect()
        }
        _ => vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::Ctx;
    use crate::views::bar;
    use smooth_compose::Gfx;

    fn state() -> State {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        State::new(Default::default(), look)
    }
    fn choose(st: &mut State, i: Island, p: Part, n: usize) {
        let Act::Set(f) = choices(st, i, p)[n].act.clone() else { panic!("not a setting") };
        f(&mut st.cfg);
        st.cfg.repair();
    }

    #[test]
    fn every_widget_offers_a_real_choice_or_none() {
        let st = state();
        for i in Island::ALL.iter().copied() {
            for p in PARTS {
                let all = choices(&st, i, p);

                assert_ne!(all.len(), 1, "{i:?} {p:?}");
                if matches!(p, Part::Look | Part::Size | Part::Click) && !all.is_empty() {
                    assert_eq!(all.iter().filter(|c| c.on).count(), 1, "{i:?} {p:?}");
                }
            }
        }
        assert!(choices(&st, Island::ShowDesktop, Part::Look).is_empty());
        assert!(choices(&st, Island::Github, Part::Click).is_empty(), "there is no profile without a name");
    }
    #[test]
    fn choices_change_the_widget_on_the_bar() {
        let (mut st, sh) = (state(), Gfx::fonts().unwrap());
        let ctx = Ctx { apps: 0, monitor: 0, w: 1920.0, h: 1080.0 };
        let wide = |st: &State| bar::size(st, &sh, ctx, Island::Cpu).0;
        let full = wide(&st);
        choose(&mut st, Island::Cpu, Part::Look, 1);

        let number = wide(&st);
        choose(&mut st, Island::Cpu, Part::Look, 2);
        assert!(full > number && number > wide(&st));
        choose(&mut st, Island::Cpu, Part::Look, 0);
        choose(&mut st, Island::Cpu, Part::Size, 0);
        assert!(wide(&st) < full);
        choose(&mut st, Island::Cpu, Part::Size, 2);
        assert!(wide(&st) > full);
        choose(&mut st, Island::Cpu, Part::Move, 2);
        assert_eq!(st.cfg.bar.order[0], Island::Cpu);
    }
}
