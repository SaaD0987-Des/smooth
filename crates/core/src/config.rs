//! Settings. One TOML file; anything missing or wrong falls back to its default.
use crate::color::Color;
use crate::date::Date;
use crate::feeds::Town;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

macro_rules! choice {
    ($(#[$m:meta])* $n:ident { $($v:ident),+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $n { #[default] $($v),+ }
        impl $n { pub const ALL: &'static [$n] = &[$($n::$v),+]; }
    };
}

choice!(Edge { Bottom, Top });
choice!(
    /// Which open apps the bar of a screen shows, when there is one on every screen. `MainAndOwn`: all of them on the
    /// main one, elsewhere those with a window there. `Own`: on each those with a window there; pins stay on the main one.
    AppsOn { Everywhere, MainAndOwn, Own }
);
choice!(
    /// When the bar leaves by itself. `Smart`: on each screen, while a window is on that screen.
    Hide { Never, Smart, Covered, Always }
);
choice!(
    /// Where the row of islands stands on the screen.
    Alignment { Center, Left, Right }
);
choice!(
    /// When the name of an app is shown beside its icon.
    AppNames { Hover, Always, Never }
);
choice!(
    /// Which limit of an account stands for all of them.
    Number { Fullest, Session, Week }
);
choice!(
    /// What the numbers and rings of the AI limits stand for.
    Count { Left, Used }
);
choice!(
    /// How much of the AI limits the bar shows: only rings, one inside the other, or also words.
    Detail { Rings, Numbers, Names }
);
choice!(
    /// Which news of the agents in T3 Code the pill tells: none, only when one cannot go on alone, or also when one is done.
    Agents { Off, Needed, All }
);
choice!(
    /// Where an AI account is shown.
    Seat { Bar, Panel, Hidden }
);
choice!(
    /// What the disk island tells: the space that is left, or how busy the drive is.
    DiskShows { Free, Activity }
);
choice!(
    /// How much a widget with a ring shows.
    GaugeLook { Full, Number, Ring }
);
choice!(NetworkLook { Both, Download, Upload });
choice!(
    /// What the GitHub widget shows: today's number and the last seven days, or one of them.
    GithubLook { Full, Number, Week }
);
choice!(
    /// Whether the screen time stands next to the apps it was spent in.
    TimeLook { Full, Time }
);
choice!(
    /// How the clock of its own is drawn.
    ClockLook { Digital, Flip, Analog, Segments }
);
choice!(
    /// Whether the world clocks have hands or only digits.
    WorldLook { Faces, Digits }
);
choice!(
    /// What the date shows: a page of a calendar, today with the time and the weather, the date in full, or the week.
    DateLook { Page, Today, Whole, Week }
);
choice!(ProgressLook { Line, Ring, Dots });
choice!(
    /// What the progress is of.
    Period { Day, Month, Year }
);
choice!(
    /// What the weather shows.
    WeatherLook { Now, Words, Details, Hours, Days, Sun }
);
choice!(
    /// The cities the world clocks know.
    City { London, NewYork, LosAngeles, Chicago, SaoPaulo, Paris, Berlin, Istanbul, Dubai, Karachi, Delhi, Singapore, Tokyo, Sydney }
);
choice!(
    /// How the charge of the battery is drawn.
    BatteryLook { Fill, Ring, Cells, Dots, Gauge }
);
choice!(
    /// What is written beside it.
    BatteryWords { Percent, Time, Nothing }
);
choice!(
    /// Whether the hungriest apps have their numbers beside them.
    TopLook { Numbers, Icons }
);
choice!(
    /// What the quick switches can switch.
    Switch { Wifi, Bluetooth, Sound, Quiet }
);
choice!(ThemeLook { Full, Icon });
choice!(
    /// The bell of the notifications, the switch for quiet, or both.
    BellLook { Both, Bell, Quiet }
);
choice!(
    /// The language of the keyboard as `EN` or as `en-US`.
    LanguageLook { Short, Whole }
);
choice!(
    /// How the song is shown: with its cover and all buttons, without the cover, as one round button, or with a line.
    PlayerLook { Full, Compact, Round, Line }
);
choice!(VolumeLook { Slider, Device });
choice!(
    /// How the next event says when it is.
    AgendaLook { Soon, Time }
);
choice!(
    /// The currencies that can be exchanged.
    Money { Usd, Eur, Gbp, Pkr, Inr, Aed, Sar, Try, Jpy, Cny, Cad, Aud }
);
choice!(RecentLook { Icons, Names });
choice!(CoinLook { Full, Price });
choice!(PlanLook { Full, Numbers, Rings });
choice!(
    /// The coins whose price can be shown.
    Coin { Btc, Eth, Bnb, Sol, Xrp, Doge, Ada, Ltc }
);

choice!(Glass { Live, Wallpaper, Solid });
choice!(Theme { Dark, Light, Auto });
choice!(MotionStyle { Springy, Calm });
choice!(MotionSpeed { Normal, Relaxed, Snappy });
choice!(Clock { Auto, H24, H12 });
choice!(Units { Celsius, Fahrenheit });
choice!(Size { Normal, Small, Large, Larger });
choice!(Engine { Google, DuckDuckGo, Bing, Brave });

impl Size {
    pub fn factor(self) -> f32 {
        match self {
            Size::Small => 0.88,
            Size::Normal => 1.0,
            Size::Large => 1.14,
            Size::Larger => 1.3,
        }
    }
}

impl Engine {
    pub fn url(self, q: &str) -> String {
        let base = match self {
            Engine::Google => "https://www.google.com/search?q=",
            Engine::DuckDuckGo => "https://duckduckgo.com/?q=",
            Engine::Bing => "https://www.bing.com/search?q=",
            Engine::Brave => "https://search.brave.com/search?q=",
        };
        format!("{base}{}", crate::search::encode(q))
    }
    pub fn name(self) -> &'static str {
        match self {
            Engine::Google => "Google",
            Engine::DuckDuckGo => "DuckDuckGo",
            Engine::Bing => "Bing",
            Engine::Brave => "Brave",
        }
    }
}

impl City {
    /// In English; it is also the key of its translation.
    pub fn name(self) -> &'static str {
        match self {
            City::London => "London",
            City::NewYork => "New York",
            City::LosAngeles => "Los Angeles",
            City::Chicago => "Chicago",
            City::SaoPaulo => "São Paulo",
            City::Paris => "Paris",
            City::Berlin => "Berlin",
            City::Istanbul => "Istanbul",
            City::Dubai => "Dubai",
            City::Karachi => "Karachi",
            City::Delhi => "Delhi",
            City::Singapore => "Singapore",
            City::Tokyo => "Tokyo",
            City::Sydney => "Sydney",
        }
    }
    /// What Windows calls its time zone.
    pub fn zone(self) -> &'static str {
        match self {
            City::London => "GMT Standard Time",
            City::NewYork => "Eastern Standard Time",
            City::LosAngeles => "Pacific Standard Time",
            City::Chicago => "Central Standard Time",
            City::SaoPaulo => "E. South America Standard Time",
            City::Paris => "Romance Standard Time",
            City::Berlin => "W. Europe Standard Time",
            City::Istanbul => "Turkey Standard Time",
            City::Dubai => "Arabian Standard Time",
            City::Karachi => "Pakistan Standard Time",
            City::Delhi => "India Standard Time",
            City::Singapore => "Singapore Standard Time",
            City::Tokyo => "Tokyo Standard Time",
            City::Sydney => "AUS Eastern Standard Time",
        }
    }
}

impl Coin {
    pub fn code(self) -> &'static str {
        match self {
            Coin::Btc => "BTC",
            Coin::Eth => "ETH",
            Coin::Bnb => "BNB",
            Coin::Sol => "SOL",
            Coin::Xrp => "XRP",
            Coin::Doge => "DOGE",
            Coin::Ada => "ADA",
            Coin::Ltc => "LTC",
        }
    }
}

impl Money {
    pub fn code(self) -> &'static str {
        match self {
            Money::Usd => "USD",
            Money::Eur => "EUR",
            Money::Gbp => "GBP",
            Money::Pkr => "PKR",
            Money::Inr => "INR",
            Money::Aed => "AED",
            Money::Sar => "SAR",
            Money::Try => "TRY",
            Money::Jpy => "JPY",
            Money::Cny => "CNY",
            Money::Cad => "CAD",
            Money::Aud => "AUD",
        }
    }
}

impl Period {
    /// How much of it is over at a moment of local time, 0 to 1.
    pub fn gone(self, now: i64) -> f32 {
        let d = Date::of(now);
        let (from, to) = match self {
            Period::Day => (d, d.add(1)),
            Period::Month => (Date::new(d.y, d.m, 1), Date::new(d.y, d.m, 1).add_months(1)),
            Period::Year => (Date::new(d.y, 1, 1), Date::new(d.y + 1, 1, 1)),
        };
        ((now - from.at(0)) as f32 / (to.at(0) - from.at(0)) as f32).clamp(0.0, 1.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Island {
    Status,
    Pill,
    Apps,
    Memory,
    Cpu,
    Disk,
    Network,
    Ai,
    Github,
    ScreenTime,
    Wallpaper,
    Clock,
    World,
    Date,
    Progress,
    Weather,
    Battery,
    TopCpu,
    TopMemory,
    Switches,
    Brightness,
    Theme,
    Notifications,
    Language,
    Keyboard,
    Player,
    Volume,
    Microphone,
    Timer,
    Focus,
    Stopwatch,
    Todo,
    Note,
    Agenda,
    DayLine,
    Whatsapp,
    Currency,
    Recent,
    Bin,
    Search,
    Capture,
    Coin,
    Leetcode,
    Claude,
    Chatgpt,
    Inbox,
    Deepseek,
    Stripe,
    Polar,
    Lemon,
    Gumroad,
    Youtube,
    Plausible,
    Datafast,
    Dub,
    Linear,
    Resend,
    Paddle,
    Dodo,
    Shopify,
    Instagram,
    Supabase,
    Revenue,
    Opencode,
    Tray,
    ShowDesktop,
}

impl Island {
    pub const ALL: &'static [Island] = &[
        Island::Status,
        Island::Pill,
        Island::Apps,
        Island::Memory,
        Island::Cpu,
        Island::Disk,
        Island::Network,
        Island::Ai,
        Island::Github,
        Island::ScreenTime,
        Island::Wallpaper,
        Island::Clock,
        Island::World,
        Island::Date,
        Island::Progress,
        Island::Weather,
        Island::Battery,
        Island::TopCpu,
        Island::TopMemory,
        Island::Switches,
        Island::Brightness,
        Island::Theme,
        Island::Notifications,
        Island::Language,
        Island::Keyboard,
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
        Island::Recent,
        Island::Bin,
        Island::Search,
        Island::Capture,
        Island::Coin,
        Island::Leetcode,
        Island::Claude,
        Island::Chatgpt,
        Island::Inbox,
        Island::Deepseek,
        Island::Stripe,
        Island::Polar,
        Island::Lemon,
        Island::Gumroad,
        Island::Youtube,
        Island::Plausible,
        Island::Datafast,
        Island::Dub,
        Island::Linear,
        Island::Resend,
        Island::Paddle,
        Island::Dodo,
        Island::Shopify,
        Island::Instagram,
        Island::Supabase,
        Island::Revenue,
        Island::Opencode,
        Island::Tray,
        Island::ShowDesktop,
    ];
    /// The pill, the apps and the status keep their place first when room runs out.
    /// They can still be switched off like the rest; this is only about who gives way.
    pub fn priority(self) -> bool {
        matches!(self, Island::Pill | Island::Apps | Island::Status)
    }
    /// Whether what it shows can be made smaller and larger.
    pub fn sizable(self) -> bool {
        !matches!(self, Island::Pill | Island::Apps | Island::Wallpaper | Island::Tray | Island::ShowDesktop)
    }
}

/// Where an island goes, among those that are on the bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shift {
    Left,
    Right,
    Start,
    End,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub look: Look,
    pub bar: Bar,
    pub widgets: Widgets,
    pub home: Home,
    pub weather: WeatherCfg,
    pub search: SearchCfg,
    pub alerts: Alerts,
    pub games: Games,
    pub feeds: Feeds,
    pub ai: Ai,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    /// `auto`, or the code of one of the languages in `i18n`.
    pub language: String,
    pub name: String,
    pub size: Size,
    pub replace_taskbar: bool,
    pub win_key: bool,
    pub alt_tab: bool,
    pub media_keys: bool,
    /// Win+V opens our list of copied things.
    pub clips_key: bool,
    pub clock: Clock,
    pub week_starts_monday: bool,
    pub welcomed: bool,
    /// Ask GitHub for new versions.
    pub updates: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub theme: Theme,
    pub glass: Glass,
    /// 0.3 (clear) – 0.95 (nearly solid).
    pub tint: f32,
    /// `#rrggbb`; empty follows the wallpaper.
    pub accent: String,
    pub font: String,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    pub marquee: bool,
    pub album_colour: bool,
    /// Dark smoked glass on the bar alone; menus and settings keep the theme.
    pub smoked_glass: bool,
    /// Clear glass on the bar alone, over a sharp picture of the wallpaper. Never together with the smoked one.
    pub liquid_glass: bool,
    /// How far its upper and lower edge bend the picture, 0 to 1.
    pub liquid_bend: f32,
    /// How blurred the picture is, 0 (sharp) to 1.
    pub liquid_frost: f32,
    /// How dark the glass is, 0 to 0.6.
    pub liquid_tint: f32,
}

impl Look {
    pub const LIQUID_BEND_DEFAULT: f32 = 0.7;
    pub const LIQUID_FROST_DEFAULT: f32 = 0.0;
    pub const LIQUID_TINT_DEFAULT: f32 = 0.16;
    pub const LIQUID_TINT_MAX: f32 = 0.6;

    /// The bar is made of one kind of glass at a time, so switching one on switches the other off.
    pub fn flip_smoked(&mut self) {
        self.smoked_glass ^= true;
        self.liquid_glass &= !self.smoked_glass;
    }
    pub fn flip_liquid(&mut self) {
        self.liquid_glass ^= true;
        self.smoked_glass &= !self.liquid_glass;
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    pub edge: Edge,
    /// Every island, in the order they stand. Switched-off ones keep their place here.
    pub order: Vec<Island>,
    /// The islands of `order` that are switched off.
    pub disabled: Vec<Island>,
    /// Which shape `order` and `disabled` have. Missing in files from before 0.7, which is how
    /// they are known and brought over once; the field-level default keeps it missing, where the
    /// defaults of the whole bar would already claim the new shape.
    #[serde(default)]
    pub order_version: Option<u32>,
    pub all_screens: bool,
    /// Only with a bar on every screen.
    pub apps_on: AppsOn,
    /// Open panels beside the bar without moving its islands.
    pub floating_panels: bool,
    /// All the widgets on one continuous piece of glass, with thin dividers between them.
    pub one_bar: bool,
    pub hide: Hide,
    /// Only while the bar never hides.
    pub reserve_space: bool,
    pub alignment: Alignment,
    /// Height of an island, before the gap above and below the apps is counted in.
    pub height: f32,
    /// Gap above and below the apps inside their island.
    pub inner_gap: f32,
    /// Gap between the app icons.
    pub icon_spacing: f32,
    /// How round the corners of the islands are.
    pub corner_radius: f32,
    /// App icon size in device-independent pixels.
    pub icon_size: f32,
    pub magnify: bool,
    pub middle_click_closes: bool,
    /// Kept in step with `app_names` for files and readers from before it existed.
    pub labels: bool,
    /// `None` until chosen: then `labels` says, as it did before.
    pub app_names: Option<AppNames>,
    /// Counts and marks on the app icons.
    pub badges: bool,
    /// Pictures of windows over the app icons.
    pub previews: bool,
    pub clock_seconds: bool,
    pub show_date: bool,
    pub show_weather: bool,
    pub disk: DiskShows,
    /// App ids. `None` until the first change: then the taskbar's own pins are used.
    pub pins: Option<Vec<String>>,
    pub hidden_apps: Vec<String>,
    pub icons: BTreeMap<String, String>,
    pub start_pins: Option<Vec<String>>,
    /// Persistent notification icon identities, in the order they were pinned.
    pub tray_pins: Vec<String>,
}

impl Bar {
    pub const ICON_SIZE_MIN: f32 = 16.0;
    pub const ICON_SIZE_MAX: f32 = 32.0;
    pub const CORNER_RADIUS_MIN: f32 = 0.0;
    pub const CORNER_RADIUS_MAX: f32 = 23.0;
    pub const CORNER_RADIUS_DEFAULT: f32 = 20.0;
    pub const HEIGHT_MIN: f32 = 32.0;
    pub const HEIGHT_MAX: f32 = 64.0;
    pub const HEIGHT_DEFAULT: f32 = 40.0;
    pub const INNER_GAP_MIN: f32 = 0.0;
    pub const INNER_GAP_MAX: f32 = 16.0;
    pub const INNER_GAP_DEFAULT: f32 = 7.0;
    pub const ICON_SPACING_MIN: f32 = 0.0;
    pub const ICON_SPACING_MAX: f32 = 20.0;
    pub const ICON_SPACING_DEFAULT: f32 = 8.0;

    /// The order a new bar starts with, and the one a reset of the order goes back to.
    pub const DEFAULT_ORDER: [Island; 66] = [
        Island::Apps,
        Island::Pill,
        Island::Disk,
        Island::Memory,
        Island::Cpu,
        Island::Status,
        Island::Ai,
        Island::Network,
        Island::Github,
        Island::ScreenTime,
        Island::Wallpaper,
        Island::Clock,
        Island::World,
        Island::Date,
        Island::Progress,
        Island::Weather,
        Island::Battery,
        Island::TopCpu,
        Island::TopMemory,
        Island::Switches,
        Island::Brightness,
        Island::Theme,
        Island::Notifications,
        Island::Language,
        Island::Keyboard,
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
        Island::Recent,
        Island::Bin,
        Island::Search,
        Island::Capture,
        Island::Coin,
        Island::Leetcode,
        Island::Claude,
        Island::Chatgpt,
        Island::Inbox,
        Island::Deepseek,
        Island::Stripe,
        Island::Polar,
        Island::Lemon,
        Island::Gumroad,
        Island::Youtube,
        Island::Plausible,
        Island::Datafast,
        Island::Dub,
        Island::Linear,
        Island::Resend,
        Island::Paddle,
        Island::Dodo,
        Island::Shopify,
        Island::Instagram,
        Island::Supabase,
        Island::Revenue,
        Island::Opencode,
        Island::Tray,
        Island::ShowDesktop,
    ];

    /// Whether this island is on the bar: it has a place in the order and is not switched off.
    pub fn shown(&self, i: Island) -> bool {
        self.order.contains(&i) && !self.disabled.contains(&i)
    }

    /// Switch an island on or off. Its place in the order stays, so switching it back on
    /// brings it back where it was.
    pub fn set_shown(&mut self, i: Island, on: bool) {
        if on {
            if !self.order.contains(&i) {
                self.order.push(i);
            }
            self.disabled.retain(|d| *d != i);
        } else if self.order.contains(&i) && !self.disabled.contains(&i) {
            self.disabled.push(i);
        }
    }

    /// The order goes back to the starting one; what is switched off stays switched off.
    pub fn reset_order(&mut self) {
        self.order = Self::DEFAULT_ORDER.to_vec();
    }

    /// Move an island among those on the bar. The switched-off ones between them keep their places.
    pub fn shift(&mut self, i: Island, to: Shift) {
        let row: Vec<usize> = (0..self.order.len()).filter(|n| self.shown(self.order[*n])).collect();
        let Some(at) = row.iter().position(|n| self.order[*n] == i) else { return };
        let goal = match to {
            Shift::Left => at.saturating_sub(1),
            Shift::Right => (at + 1).min(row.len() - 1),
            Shift::Start => 0,
            Shift::End => row.len() - 1,
        };
        self.order.remove(row[at]);
        self.order.insert(row[goal], i);
    }

    /// When app names are shown, from `app_names` if it was chosen, else from the older `labels`.
    pub fn names(&self) -> AppNames {
        match self.app_names {
            Some(n) => n,
            None if self.labels => AppNames::Hover,
            None => AppNames::Never,
        }
    }

    /// How tall an island stands: the chosen height, with the gap above and below the apps
    /// counted against the starting gap, so a wider gap makes a taller island.
    pub fn island_height(&self) -> f32 {
        (self.height + 2.0 * (self.inner_gap - Self::INNER_GAP_DEFAULT)).clamp(24.0, 84.0)
    }

    /// The pill stands a little taller than the islands beside it.
    pub fn pill_height(&self) -> f32 {
        self.island_height() + 6.0
    }

    pub fn toggle_tray_pin(&mut self, key: &str) {
        if self.tray_pins.iter().any(|k| k == key) {
            self.tray_pins.retain(|k| k != key);
        } else {
            self.tray_pins.push(key.to_owned());
            // A pinned icon needs its island: switch the tray on, and give it a place if it has none.
            self.disabled.retain(|i| *i != Island::Tray);
            if !self.order.contains(&Island::Tray) {
                let at = self.order.iter().position(|i| *i == Island::Status).unwrap_or(0);
                self.order.insert(at, Island::Tray);
            }
        }
    }
}

/// What was chosen about single widgets.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Widgets {
    /// Those that are smaller or larger than usual.
    pub small: Vec<Island>,
    pub large: Vec<Island>,
    /// Those a click on which goes to Windows or the web instead of opening their panel.
    pub direct: Vec<Island>,
    pub memory: GaugeLook,
    pub cpu: GaugeLook,
    pub disk: GaugeLook,
    pub network: NetworkLook,
    pub github: GithubLook,
    pub screen_time: TimeLook,
    pub clock: ClockLook,
    /// Of the clock of its own. The one beside the status has its switches in `Bar`.
    pub clock_seconds: bool,
    pub clock_date: bool,
    pub world: WorldLook,
    /// One to three, in the order they were chosen.
    pub cities: Vec<City>,
    pub date: DateLook,
    pub progress: ProgressLook,
    pub period: Period,
    pub weather: WeatherLook,
    pub battery: BatteryLook,
    pub battery_words: BatteryWords,
    pub top_cpu: TopLook,
    pub top_memory: TopLook,
    /// At least one, in the order of `Switch`.
    pub switches: Vec<Switch>,
    pub theme: ThemeLook,
    pub bell: BellLook,
    pub language: LanguageLook,
    pub player: PlayerLook,
    pub volume: VolumeLook,
    pub agenda: AgendaLook,
    /// Never the same two.
    pub money_from: Money,
    pub money_to: Money,
    pub recent: RecentLook,
    pub bin: ThemeLook,
    pub search: ThemeLook,
    pub capture: ThemeLook,
    pub coin: Coin,
    pub coin_look: CoinLook,
    pub claude: PlanLook,
    pub chatgpt: PlanLook,
    pub inbox: ThemeLook,
    /// Those of services with a key that show only their number.
    pub bare: Vec<Island>,
}

impl Default for Widgets {
    fn default() -> Self {
        Self {
            small: vec![],
            large: vec![],
            direct: vec![],
            memory: GaugeLook::Full,
            cpu: GaugeLook::Full,
            disk: GaugeLook::Full,
            network: NetworkLook::Both,
            github: GithubLook::Full,
            screen_time: TimeLook::Full,
            clock: ClockLook::Digital,
            clock_seconds: false,
            clock_date: false,
            world: WorldLook::Faces,
            cities: vec![City::London, City::NewYork, City::Tokyo],
            date: DateLook::Page,
            progress: ProgressLook::Line,
            period: Period::Day,
            weather: WeatherLook::Now,
            battery: BatteryLook::Fill,
            battery_words: BatteryWords::Percent,
            top_cpu: TopLook::Numbers,
            top_memory: TopLook::Numbers,
            switches: vec![Switch::Wifi, Switch::Bluetooth],
            theme: ThemeLook::Full,
            bell: BellLook::Both,
            language: LanguageLook::Short,
            player: PlayerLook::Full,
            volume: VolumeLook::Slider,
            agenda: AgendaLook::Soon,
            money_from: Money::Usd,
            money_to: Money::Eur,
            recent: RecentLook::Icons,
            bin: ThemeLook::Full,
            search: ThemeLook::Full,
            capture: ThemeLook::Full,
            coin: Coin::Btc,
            coin_look: CoinLook::Full,
            claude: PlanLook::Full,
            chatgpt: PlanLook::Full,
            inbox: ThemeLook::Full,
            bare: vec![],
        }
    }
}

impl Widgets {
    /// How many world clocks there can be.
    pub const CITIES: usize = 3;
    pub fn size(&self, i: Island) -> Size {
        if !i.sizable() {
            Size::Normal
        } else if self.small.contains(&i) {
            Size::Small
        } else if self.large.contains(&i) {
            Size::Large
        } else {
            Size::Normal
        }
    }
    pub fn set_size(&mut self, i: Island, s: Size) {
        self.small.retain(|x| *x != i);
        self.large.retain(|x| *x != i);
        match s {
            Size::Small => self.small.push(i),
            Size::Normal => {}
            Size::Large | Size::Larger => self.large.push(i),
        }
    }
    pub fn set_direct(&mut self, i: Island, on: bool) {
        self.direct.retain(|x| *x != i);
        if on {
            self.direct.push(i);
        }
    }
    pub fn set_bare(&mut self, i: Island, on: bool) {
        self.bare.retain(|x| *x != i);
        if on {
            self.bare.push(i);
        }
    }
    /// Add a switch or take it away; the last one stays.
    pub fn toggle_switch(&mut self, s: Switch) {
        if !self.switches.contains(&s) {
            self.switches.push(s);
        } else if self.switches.len() > 1 {
            self.switches.retain(|x| *x != s);
        }
    }
    /// Add a city or take it away. One more than there is room for takes the place of the oldest, and the last one stays.
    pub fn toggle_city(&mut self, city: City) {
        if !self.cities.contains(&city) {
            self.cities.push(city);
            if self.cities.len() > Self::CITIES {
                self.cities.remove(0);
            }
        } else if self.cities.len() > 1 {
            self.cities.retain(|c| *c != city);
        }
    }
    /// Whether it is a ring without any words.
    pub fn only_ring(&self, i: Island) -> bool {
        match i {
            Island::Memory => self.memory == GaugeLook::Ring,
            Island::Cpu => self.cpu == GaugeLook::Ring,
            Island::Disk => self.disk == GaugeLook::Ring,
            _ => false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub media: bool,
    pub timer: bool,
    pub stash: bool,
    pub todo: bool,
    pub notifications: bool,
    pub calendar: bool,
    pub focus_minutes: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherCfg {
    pub town: Option<Town>,
    pub units: Units,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchCfg {
    pub engine: Engine,
    pub files: bool,
    pub recent: bool,
    /// Every app below the pins in Start; without it the search still finds them.
    pub all_apps: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub do_not_disturb: bool,
    pub in_pill: bool,
    pub codes: bool,
    pub seconds: u32,
    pub agents: Agents,
    /// Screenshots wait in the pill for a moment, to be dragged somewhere.
    pub shots: bool,
    pub muted: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Games {
    pub step_aside: bool,
    pub exes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Feeds {
    pub github: String,
    pub leetcode: String,
    /// The channel, as `@name`.
    pub youtube: String,
    /// The site, as `example.com`.
    pub plausible: String,
    /// The store, as `name.myshopify.com`.
    pub shopify: String,
    /// The short ID of the project.
    pub supabase: String,
    pub calendars: Vec<String>,
    pub clipboard: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ai {
    /// Read what T3 Code knows.
    pub t3: bool,
    /// Read what the Claude app and Claude Code tell.
    pub claude: bool,
    pub codex: bool,
    /// Files and https addresses with numbers of one's own.
    pub sources: Vec<String>,
    pub number: Number,
    pub count: Count,
    pub detail: Detail,
    pub warn: bool,
    /// By account. For the others see `usage::seats`.
    pub accounts: BTreeMap<String, Seat>,
}

impl Default for General {
    fn default() -> Self {
        Self {
            language: crate::i18n::AUTO.into(),
            name: String::new(),
            size: Size::Normal,
            replace_taskbar: true,
            win_key: true,
            alt_tab: true,
            media_keys: true,
            clips_key: true,
            clock: Clock::Auto,
            week_starts_monday: true,
            welcomed: false,
            updates: true,
        }
    }
}
impl Default for Look {
    fn default() -> Self {
        Self {
            theme: Theme::Auto,
            glass: Glass::Live,
            tint: 0.62,
            accent: String::new(),
            font: String::new(),
            style: MotionStyle::Springy,
            speed: MotionSpeed::Normal,
            marquee: true,
            album_colour: true,
            smoked_glass: false,
            liquid_glass: false,
            liquid_bend: Self::LIQUID_BEND_DEFAULT,
            liquid_frost: Self::LIQUID_FROST_DEFAULT,
            liquid_tint: Self::LIQUID_TINT_DEFAULT,
        }
    }
}
impl Default for Bar {
    fn default() -> Self {
        use Island::*;
        Self {
            edge: Edge::Bottom,
            order: Self::DEFAULT_ORDER.to_vec(),
            disabled: Self::DEFAULT_ORDER.into_iter().filter(|i| !matches!(i, Apps | Pill | Disk | Memory | Cpu | Status | Ai)).collect(),
            order_version: Some(1),
            all_screens: true,
            apps_on: AppsOn::Everywhere,
            floating_panels: false,
            one_bar: false,
            hide: Hide::Smart,
            reserve_space: true,
            alignment: Alignment::Center,
            height: Self::HEIGHT_DEFAULT,
            inner_gap: Self::INNER_GAP_DEFAULT,
            icon_spacing: Self::ICON_SPACING_DEFAULT,
            corner_radius: Self::CORNER_RADIUS_DEFAULT,
            icon_size: 26.0,
            magnify: true,
            middle_click_closes: false,
            labels: true,
            app_names: None,
            badges: true,
            previews: true,
            clock_seconds: false,
            show_date: true,
            show_weather: true,
            disk: DiskShows::Free,
            pins: None,
            hidden_apps: vec![],
            icons: BTreeMap::new(),
            start_pins: None,
            tray_pins: vec![],
        }
    }
}
impl Default for Home {
    fn default() -> Self {
        Self { media: true, timer: true, stash: true, todo: true, notifications: true, calendar: true, focus_minutes: 25 }
    }
}
impl Default for WeatherCfg {
    fn default() -> Self {
        Self { town: None, units: Units::Celsius }
    }
}
impl Default for SearchCfg {
    fn default() -> Self {
        Self { engine: Engine::Google, files: true, recent: true, all_apps: true }
    }
}
impl Default for Alerts {
    fn default() -> Self {
        Self { do_not_disturb: false, in_pill: true, codes: true, seconds: 6, agents: Agents::Off, shots: true, muted: vec![] }
    }
}
impl Default for Games {
    fn default() -> Self {
        Self { step_aside: true, exes: vec![] }
    }
}
impl Default for Feeds {
    fn default() -> Self {
        Self { github: String::new(), leetcode: String::new(), youtube: String::new(), plausible: String::new(), shopify: String::new(), supabase: String::new(), calendars: vec![], clipboard: true }
    }
}

impl Default for Ai {
    fn default() -> Self {
        Self { t3: true, claude: true, codex: true, sources: vec![], number: Number::Fullest, count: Count::Left, detail: Detail::Rings, warn: true, accounts: BTreeMap::new() }
    }
}
impl Ai {
    /// What to show for a limit of which this share, 0–1, is used.
    pub fn shown(&self, used: f32) -> f32 {
        match self.count {
            Count::Left => 1.0 - used,
            Count::Used => used,
        }
    }
}
impl Config {
    /// One bad value must not throw away the whole file, so each section is read on its own.
    pub fn parse(text: &str) -> Config {
        let Ok(t) = text.parse::<toml::Table>() else { return Config::default() };
        fn section<T: for<'a> Deserialize<'a> + Default + Serialize>(t: &toml::Table, k: &str) -> T {
            let Some(v) = t.get(k) else { return T::default() };
            if let Ok(x) = v.clone().try_into() {
                return x;
            }
            // Drop the keys that do not parse, keep the rest.
            let mut good = toml::Table::new();
            for (key, val) in v.as_table().into_iter().flatten() {
                let mut one = toml::Table::new();
                one.insert(key.clone(), val.clone());
                if toml::Value::Table(one).try_into::<T>().is_ok() {
                    good.insert(key.clone(), val.clone());
                }
            }
            toml::Value::Table(good).try_into().unwrap_or_default()
        }
        let mut c = Config {
            general: section(&t, "general"),
            look: section(&t, "look"),
            bar: section(&t, "bar"),
            widgets: section(&t, "widgets"),
            home: section(&t, "home"),
            weather: section(&t, "weather"),
            search: section(&t, "search"),
            alerts: section(&t, "alerts"),
            games: section(&t, "games"),
            feeds: section(&t, "feeds"),
            ai: section(&t, "ai"),
        };
        // A bar table without `order_version` is from before 0.7: its order held only the islands
        // that were on. Bring it over once — what was on stays on, in the new starting order, and
        // the bar hides smartly from then on. No bar table at all is a new file, whose defaults
        // already are the new shape. The marker is written back, so this never runs twice and a
        // later choice of `never` is left alone.
        let old_bar = t.get("bar").and_then(|v| v.as_table()).is_some_and(|b| !b.contains_key("order_version"));
        if old_bar {
            let mut enabled: Vec<Island> = vec![];
            for i in &c.bar.order {
                if !enabled.contains(i) {
                    enabled.push(*i);
                }
            }
            c.bar.order = Bar::DEFAULT_ORDER.to_vec();
            c.bar.disabled = Bar::DEFAULT_ORDER.iter().copied().filter(|i| !enabled.contains(i)).collect();
            c.bar.hide = Hide::Smart;
            c.bar.order_version = Some(1);
            if c.bar.app_names.is_none() && !c.bar.labels {
                c.bar.app_names = Some(AppNames::Never);
            }
        }
        c.repair();
        c
    }
    /// The taskbar settings go back to how they start. The order of the islands, which of them
    /// are off, the pins and the other choices of one's own stay as they are.
    pub fn reset_taskbar_settings(&mut self) {
        let old = std::mem::take(&mut self.bar);
        self.bar = Bar {
            order: old.order,
            disabled: old.disabled,
            pins: old.pins,
            hidden_apps: old.hidden_apps,
            icons: old.icons,
            start_pins: old.start_pins,
            tray_pins: old.tray_pins,
            disk: old.disk,
            ..Bar::default()
        };
        self.look = Look::default();
        self.general.clock = Clock::Auto;
    }
    /// Whether a clock that can be seen counts the seconds. The gallery shows every widget, on the bar or not.
    pub fn counts_seconds(&self, bar: bool, gallery: bool) -> bool {
        let seen = |i: Island| gallery || bar && self.bar.shown(i);
        seen(Island::Status) && self.bar.clock_seconds || seen(Island::Clock) && self.widgets.clock_seconds
    }
    /// Does anything need the notifications of other programs? If not, nobody reads them.
    pub fn reads_notifications(&self) -> bool {
        self.home.notifications || self.alerts.in_pill || self.alerts.codes
    }
    pub fn repair(&mut self) {
        // A language this version does not have, from a newer one or a typo, follows the system.
        if crate::i18n::find(&self.general.language).is_none() {
            self.general.language = crate::i18n::AUTO.into();
        }
        // Every island has a place in the order, once; one that has none goes to the end,
        // switched off. None is forced on, the pill, the apps and the status included.
        let mut seen = std::collections::HashSet::new();
        self.bar.order.retain(|i| seen.insert(*i));
        seen.clear();
        self.bar.disabled.retain(|i| seen.insert(*i));
        self.bar.disabled.retain(|i| self.bar.order.contains(i));
        for i in Island::ALL {
            if !self.bar.order.contains(i) {
                // The button for the desktop keeps the last place, if it has it.
                let last = self.bar.order.last() == Some(&Island::ShowDesktop);
                self.bar.order.insert(self.bar.order.len() - last as usize, *i);
                if !self.bar.disabled.contains(i) {
                    self.bar.disabled.push(*i);
                }
            }
        }
        self.look.tint = if self.look.tint.is_finite() { self.look.tint.clamp(0.3, 0.95) } else { 0.62 };
        let part = |v: f32, most: f32, usual: f32| if v.is_finite() { v.clamp(0.0, most) } else { usual };
        self.look.liquid_bend = part(self.look.liquid_bend, 1.0, Look::LIQUID_BEND_DEFAULT);
        self.look.liquid_frost = part(self.look.liquid_frost, 1.0, Look::LIQUID_FROST_DEFAULT);
        self.look.liquid_tint = part(self.look.liquid_tint, Look::LIQUID_TINT_MAX, Look::LIQUID_TINT_DEFAULT);
        // A file that asks for both kinds of glass gets the clear one.
        self.look.smoked_glass &= !self.look.liquid_glass;
        let w = &mut self.widgets;
        for list in [&mut w.small, &mut w.large, &mut w.direct, &mut w.bare] {
            list.sort_unstable();
            list.dedup();
        }
        w.large.retain(|i| !w.small.contains(i));
        let mut seen = vec![];
        w.cities.retain(|city| {
            let new = !seen.contains(city);
            seen.push(*city);
            new
        });
        w.cities.truncate(Widgets::CITIES);
        if w.cities.is_empty() {
            w.cities = Widgets::default().cities;
        }
        let wanted = std::mem::take(&mut w.switches);
        w.switches = Switch::ALL.iter().copied().filter(|s| wanted.contains(s)).collect();
        if w.switches.is_empty() {
            w.switches = Widgets::default().switches;
        }
        if w.money_from == w.money_to {
            w.money_to = if w.money_from == Money::Eur { Money::Usd } else { Money::Eur };
        }
        self.bar.icon_size = if self.bar.icon_size.is_finite() { self.bar.icon_size.clamp(Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX).round() } else { 26.0 };
        self.bar.corner_radius = if self.bar.corner_radius.is_finite() { self.bar.corner_radius.clamp(Bar::CORNER_RADIUS_MIN, Bar::CORNER_RADIUS_MAX).round() } else { Bar::CORNER_RADIUS_DEFAULT };
        self.bar.height = if self.bar.height.is_finite() { self.bar.height.clamp(Bar::HEIGHT_MIN, Bar::HEIGHT_MAX).round() } else { Bar::HEIGHT_DEFAULT };
        self.bar.inner_gap = if self.bar.inner_gap.is_finite() { self.bar.inner_gap.clamp(Bar::INNER_GAP_MIN, Bar::INNER_GAP_MAX).round() } else { Bar::INNER_GAP_DEFAULT };
        self.bar.icon_spacing = if self.bar.icon_spacing.is_finite() { self.bar.icon_spacing.clamp(Bar::ICON_SPACING_MIN, Bar::ICON_SPACING_MAX).round() } else { Bar::ICON_SPACING_DEFAULT };
        self.bar.labels = self.bar.names() != AppNames::Never;
        if !matches!(self.look.accent.as_str(), "" | "windows") && Color::parse(&self.look.accent).is_none() {
            self.look.accent.clear();
        }
        self.alerts.seconds = self.alerts.seconds.clamp(2, 60);
        self.home.focus_minutes = self.home.focus_minutes.clamp(1, 240);
    }
    pub fn load(path: &Path) -> Config {
        let Some(t) = crate::store::read(path) else { return Config::default() };
        if t.parse::<toml::Table>().is_err() {
            // A slip made by hand would otherwise be lost for good with the next change.
            let _ = std::fs::copy(path, path.with_extension("broken.toml"));
        }
        Config::parse(&t)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        crate::store::write_atomic(path, text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn middle_click_keeps_the_old_default_and_remembers_the_choice() {
        let mut c = Config::parse("[bar]\nmagnify = false");
        assert!(!c.bar.middle_click_closes);
        c.bar.middle_click_closes = true;
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert!(saved.bar.middle_click_closes);
        assert!(!saved.bar.magnify);
    }

    #[test]
    fn round_trip() {
        let mut c = Config::default();
        c.bar.icons.insert("app".into(), "C:\\x.png".into());
        c.weather.town = Some(Town { name: "Łódź".into(), region: "PL".into(), lat: 51.7, lon: 19.4 });
        c.bar.pins = Some(vec!["a".into()]);
        assert!(!Config::parse("[bar]\nall_screens = false").bar.floating_panels);
        c.bar.floating_panels = true;
        // Show desktop has its place in the order from the start, switched off.
        assert!(c.bar.order.contains(&Island::ShowDesktop) && !c.bar.shown(Island::ShowDesktop));
        c.bar.set_shown(Island::ShowDesktop, true);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }

    #[test]
    fn tray_pins_keep_their_order_and_their_place_on_the_bar() {
        // An old order of three: those three stay on, in the new starting order, the rest off.
        let mut c = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\"]");
        assert!(c.bar.tray_pins.is_empty());
        assert_eq!(c.bar.order, Bar::DEFAULT_ORDER);
        for i in [Island::Status, Island::Pill, Island::Apps] {
            assert!(c.bar.shown(i), "{i:?}");
        }
        for i in Bar::DEFAULT_ORDER.iter().copied().filter(|i| ![Island::Status, Island::Pill, Island::Apps].contains(i)) {
            assert!(!c.bar.shown(i), "{i:?}");
        }
        assert!(c.bar.disabled.contains(&Island::Tray));
        // Pinning switches the tray on, in its place in the starting order.
        c.bar.toggle_tray_pin("app:chat:1");
        c.bar.toggle_tray_pin("guid:2222");
        assert_eq!(c.bar.tray_pins, ["app:chat:1", "guid:2222"]);
        assert!(c.bar.shown(Island::Tray) && !c.bar.disabled.contains(&Island::Tray));
        assert!(c.bar.order.windows(2).any(|pair| pair == [Island::Tray, Island::ShowDesktop]));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        // Unpinning leaves the tray on.
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.tray_pins, ["guid:2222"]);
        assert!(c.bar.shown(Island::Tray));
        c.bar.order.rotate_left(1);
        let tray_at = c.bar.order.iter().position(|i| *i == Island::Tray);
        c.bar.toggle_tray_pin("guid:2222");
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.order.iter().position(|i| *i == Island::Tray), tray_at, "a tray with a place keeps it");
        assert_eq!(c.bar.order.iter().filter(|i| **i == Island::Tray).count(), 1);
        // A tray with no place at all is put before the status when an icon is pinned.
        c.bar.order.retain(|i| *i != Island::Tray);
        c.bar.disabled.push(Island::Tray);
        c.bar.toggle_tray_pin("app:chat:1");
        c.bar.toggle_tray_pin("guid:2222");
        assert!(c.bar.shown(Island::Tray));
        assert!(c.bar.order.windows(2).any(|pair| pair == [Island::Tray, Island::Status]));
        assert_eq!(c.bar.order.iter().filter(|i| **i == Island::Tray).count(), 1);
    }
    #[test]
    fn languages_round_trip() {
        for lang in ["auto", "en", "pl", "ru"] {
            let c = Config::parse(&format!("[general]\nlanguage = \"{lang}\"\n"));
            assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
            assert_eq!(c.general.language, lang);
        }
        assert_eq!(Config::parse("[general]\nlanguage = \"unknown\"\n").general.language, "auto");
    }
    #[test]
    fn one_bad_value_costs_one_value() {
        let c = Config::parse("[look]\ntint = \"lots\"\nglass = \"solid\"\n[general]\nname = \"Ola\"\nsize = \"gigantic\"\n[bar]\norder = [\"cpu\", \"cpu\"]\n");
        assert_eq!((c.look.glass, c.look.tint, c.general.name.as_str(), c.general.size), (Glass::Solid, 0.62, "Ola", Size::Normal));
        // The old order held only the processor, twice: it alone stays on. The pill, the apps and
        // the status have their place in the order once, switched off like the rest.
        assert!(c.bar.shown(Island::Cpu) && c.bar.hide == Hide::Smart);
        for must in [Island::Pill, Island::Apps, Island::Status] {
            assert_eq!(c.bar.order.iter().filter(|i| **i == must).count(), 1);
            assert!(!c.bar.shown(must), "{must:?}");
        }
        assert_eq!(Config::parse("not toml ["), Config::default());
    }
    #[test]
    fn limits_count_down_unless_told_otherwise() {
        let ai = |s: &str| Config::parse(s).ai;
        assert_eq!((ai("").shown(0.25), ai("[ai]\ncount = \"used\"\n").shown(0.25)), (0.75, 0.25));
    }
    #[test]
    fn a_broken_file_is_kept() {
        let p = std::env::temp_dir().join(format!("smooth-{}.toml", std::process::id()));
        std::fs::write(&p, "[look\ntint = 0.5").unwrap();
        assert_eq!(Config::load(&p), Config::default());
        let copy = p.with_extension("broken.toml");
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "[look\ntint = 0.5");
        let _ = (std::fs::remove_file(p), std::fs::remove_file(copy));
    }
    #[test]
    fn values_are_clamped() {
        let c = Config::parse("[look]\ntint = 9.0\naccent = \"red\"\n[alerts]\nseconds = 0\n");
        assert_eq!((c.look.tint, c.look.accent.as_str(), c.alerts.seconds), (0.95, "", 2));
        assert_eq!(Config::parse("[look]\naccent = \"windows\"\n").look.accent, "windows");
    }
    #[test]
    fn a_new_bar_hides_smartly_in_the_starting_order() {
        let c = Config::default();
        assert_eq!(c.bar.hide, Hide::Smart);
        assert_eq!(c.bar.order, Bar::DEFAULT_ORDER);
        let on = [Island::Apps, Island::Pill, Island::Disk, Island::Memory, Island::Cpu, Island::Status, Island::Ai];
        assert_eq!(c.bar.disabled, Bar::DEFAULT_ORDER.into_iter().filter(|i| !on.contains(i)).collect::<Vec<_>>());
        assert_eq!(c.bar.order_version, Some(1));
        assert_eq!((c.bar.corner_radius, c.bar.height, c.bar.inner_gap, c.bar.icon_spacing), (20.0, 40.0, 7.0, 8.0));
        assert_eq!((c.bar.alignment, c.bar.app_names, c.bar.names(), c.bar.labels), (Alignment::Center, None, AppNames::Hover, true));
        assert!(c.bar.badges && c.bar.previews && !c.bar.clock_seconds && c.bar.show_date && c.bar.show_weather);
        // No file, and a file without a bar table, both start this way.
        assert_eq!(Config::parse(""), c);
        assert_eq!(Config::parse("[general]\nname = \"Ola\"\n").bar, c.bar);
        for i in [Island::Pill, Island::Apps, Island::Status] {
            assert!(i.priority(), "{i:?}");
        }
        assert!(!Island::Cpu.priority());
    }
    #[test]
    fn an_old_bar_keeps_what_was_on_and_is_brought_over_once() {
        let old = "[bar]\norder = [\"cpu\", \"status\", \"pill\", \"apps\", \"cpu\"]\nhide = \"never\"\nlabels = false\n";
        let c = Config::parse(old);
        assert_eq!(c.bar.order, Bar::DEFAULT_ORDER);
        assert_eq!(c.bar.hide, Hide::Smart);
        assert_eq!(c.bar.order_version, Some(1));
        for i in Bar::DEFAULT_ORDER {
            assert_eq!(c.bar.shown(i), [Island::Cpu, Island::Status, Island::Pill, Island::Apps].contains(&i), "{i:?}");
        }
        let on = [Island::Cpu, Island::Status, Island::Pill, Island::Apps];
        assert_eq!(c.bar.disabled, Bar::DEFAULT_ORDER.into_iter().filter(|i| !on.contains(i)).collect::<Vec<_>>());
        // Names were off and stay off, now said the new way as well.
        assert_eq!((c.bar.app_names, c.bar.names(), c.bar.labels), (Some(AppNames::Never), AppNames::Never, false));
        // Written back and read again, nothing moves: the bringing-over does not run twice.
        let saved = toml::to_string_pretty(&c).unwrap();
        assert_eq!(Config::parse(&saved), c);
        // And a `never` chosen after that is the user's, and stays.
        let mut c = c;
        c.bar.hide = Hide::Never;
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert_eq!(saved, c);
        assert_eq!(saved.bar.hide, Hide::Never);
        let direct = Config::parse("[bar]\norder_version = 1\nhide = \"never\"\norder = [\"apps\"]\ndisabled = []\n");
        assert_eq!(direct.bar.hide, Hide::Never);
        assert!(direct.bar.shown(Island::Apps) && !direct.bar.shown(Island::Pill));
    }
    #[test]
    fn an_island_switched_back_on_returns_to_its_place() {
        let mut bar = Bar::default();
        let at = bar.order.iter().position(|i| *i == Island::Memory);
        bar.set_shown(Island::Memory, false);
        assert!(!bar.shown(Island::Memory));
        assert_eq!(bar.order.iter().position(|i| *i == Island::Memory), at);
        bar.set_shown(Island::Memory, true);
        assert!(bar.shown(Island::Memory) && !bar.disabled.contains(&Island::Memory));
        assert_eq!(bar.order.iter().position(|i| *i == Island::Memory), at);
        // Switching off twice, and on twice, changes nothing the second time.
        bar.set_shown(Island::ShowDesktop, true);
        bar.set_shown(Island::ShowDesktop, true);
        assert!(bar.shown(Island::ShowDesktop));
        bar.set_shown(Island::ShowDesktop, false);
        bar.set_shown(Island::ShowDesktop, false);
        assert_eq!(bar.disabled.iter().filter(|i| **i == Island::ShowDesktop).count(), 1);
    }
    #[test]
    fn resetting_the_order_keeps_what_is_off() {
        let mut bar = Bar::default();
        bar.order.reverse();
        bar.disabled = vec![Island::Cpu, Island::Tray];
        bar.reset_order();
        assert_eq!(bar.order, Bar::DEFAULT_ORDER);
        assert_eq!(bar.disabled, [Island::Cpu, Island::Tray]);
        assert!(!bar.shown(Island::Cpu) && bar.shown(Island::Apps));
    }
    #[test]
    fn bar_sizes_are_clamped_and_rounded() {
        let mut c = Config::default();
        let check = |c: &mut Config, corner: f32, height: f32, gap: f32, spacing: f32| {
            c.bar.corner_radius = corner;
            c.bar.height = height;
            c.bar.inner_gap = gap;
            c.bar.icon_spacing = spacing;
            c.repair();
            (c.bar.corner_radius, c.bar.height, c.bar.inner_gap, c.bar.icon_spacing)
        };
        assert_eq!(check(&mut c, 99.0, 999.0, 99.0, 99.0), (23.0, 64.0, 16.0, 20.0));
        assert_eq!(check(&mut c, -5.0, 1.0, -1.0, -1.0), (0.0, 32.0, 0.0, 0.0));
        assert_eq!(check(&mut c, f32::NAN, f32::NAN, f32::NAN, f32::NAN), (20.0, 40.0, 7.0, 8.0));
        assert_eq!(check(&mut c, f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::NEG_INFINITY), (20.0, 40.0, 7.0, 8.0));
        assert_eq!(check(&mut c, 12.6, 44.4, 3.5, 9.6), (13.0, 44.0, 4.0, 10.0));
        // Repair neither brings an old bar over nor switches anything on by itself.
        c.bar.order_version = Some(1);
        c.bar.hide = Hide::Never;
        c.repair();
        assert_eq!(c.bar.hide, Hide::Never);
    }
    #[test]
    fn the_gap_above_and_below_the_apps_makes_the_island_taller() {
        let mut bar = Bar::default();
        assert_eq!((bar.island_height(), bar.pill_height()), (40.0, 46.0));
        bar.inner_gap = 0.0;
        assert_eq!(bar.island_height(), 26.0);
        bar.inner_gap = 16.0;
        assert_eq!(bar.island_height(), 58.0);
        bar.height = 50.0;
        bar.inner_gap = 7.0;
        assert_eq!((bar.island_height(), bar.pill_height()), (50.0, 56.0));
    }
    #[test]
    fn smoked_glass_and_one_bar_start_off_and_old_files_load() {
        let c = Config::parse("[look]\ntheme = \"dark\"\n[bar]\norder_version = 1\n");
        assert!(!c.look.smoked_glass && !c.bar.one_bar);
        let c = Config::parse("[look]\nsmoked_glass = true\n[bar]\norder_version = 1\none_bar = true\n");
        assert!(c.look.smoked_glass && c.bar.one_bar);
    }
    #[test]
    fn the_bar_has_one_kind_of_glass_at_a_time() {
        let mut c = Config::parse("[look]\nsmoked_glass = true\n");
        assert!(c.look.smoked_glass && !c.look.liquid_glass);
        assert_eq!((c.look.liquid_bend, c.look.liquid_frost, c.look.liquid_tint), (0.7, 0.0, 0.16));
        c.look.flip_liquid();
        assert!(c.look.liquid_glass && !c.look.smoked_glass);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.look.flip_smoked();
        assert!(c.look.smoked_glass && !c.look.liquid_glass);
        c.look.flip_smoked();
        assert!(!c.look.smoked_glass && !c.look.liquid_glass);
        let mut c = Config::parse("[look]\nsmoked_glass = true\nliquid_glass = true\nliquid_bend = 9.0\nliquid_frost = -1.0\nliquid_tint = 1.0\n");
        assert!(c.look.liquid_glass && !c.look.smoked_glass);
        assert_eq!((c.look.liquid_bend, c.look.liquid_frost, c.look.liquid_tint), (1.0, 0.0, 0.6));
        c.reset_taskbar_settings();
        assert!(!c.look.liquid_glass);
    }
    #[test]
    fn an_island_moves_past_those_on_the_bar() {
        let mut bar = Bar::default();
        bar.set_shown(Island::Disk, false);
        bar.shift(Island::Memory, Shift::Left);
        assert_eq!(bar.order[..5], [Island::Apps, Island::Memory, Island::Pill, Island::Disk, Island::Cpu]);
        bar.shift(Island::Memory, Shift::End);
        assert_eq!(bar.order[..7], [Island::Apps, Island::Pill, Island::Disk, Island::Cpu, Island::Status, Island::Ai, Island::Memory]);
        let before = bar.order.clone();
        bar.shift(Island::Memory, Shift::Right);
        assert_eq!(bar.order, before, "it is the last one already");
        bar.shift(Island::Disk, Shift::Start);
        assert_eq!(bar.order, before, "one that is off does not move");
        bar.shift(Island::Memory, Shift::Start);
        assert_eq!(bar.order[0], Island::Memory);
    }

    #[test]
    fn widget_choices_are_kept() {
        let mut c = Config::default();
        assert_eq!(c.widgets.size(Island::Cpu), Size::Normal);
        c.widgets.set_size(Island::Cpu, Size::Small);
        c.widgets.set_size(Island::Cpu, Size::Large);
        c.widgets.set_size(Island::Pill, Size::Large);
        assert_eq!((c.widgets.size(Island::Cpu), c.widgets.size(Island::Pill)), (Size::Large, Size::Normal));
        c.widgets.set_direct(Island::Cpu, true);
        c.widgets.memory = GaugeLook::Ring;
        c.widgets.network = NetworkLook::Download;
        c.repair();
        assert!(c.widgets.only_ring(Island::Memory) && !c.widgets.only_ring(Island::Cpu));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        let c = Config::parse("[widgets]\nsmall = [\"cpu\", \"cpu\"]\nlarge = [\"cpu\", \"disk\"]\nmemory = \"huge\"\n");
        assert_eq!((c.widgets.small, c.widgets.large, c.widgets.memory), (vec![Island::Cpu], vec![Island::Disk], GaugeLook::Full));
    }
    #[test]
    fn resetting_the_taskbar_settings_keeps_ones_own_choices() {
        let mut c = Config::default();
        c.bar.order.reverse();
        c.bar.disabled = vec![Island::Cpu];
        c.bar.pins = Some(vec!["a".into()]);
        c.bar.hidden_apps = vec!["b".into()];
        c.bar.icons.insert("a".into(), "C:\\x.png".into());
        c.bar.start_pins = Some(vec!["c".into()]);
        c.bar.tray_pins = vec!["guid:1".into()];
        c.bar.disk = DiskShows::Activity;
        c.bar.hide = Hide::Always;
        c.bar.alignment = Alignment::Left;
        c.bar.corner_radius = 0.0;
        c.bar.height = 64.0;
        c.bar.inner_gap = 16.0;
        c.bar.icon_spacing = 0.0;
        c.bar.app_names = Some(AppNames::Always);
        c.bar.badges = false;
        c.bar.previews = false;
        c.bar.clock_seconds = true;
        c.bar.show_date = false;
        c.bar.show_weather = false;
        c.look.theme = Theme::Dark;
        c.look.tint = 0.9;
        c.look.smoked_glass = true;
        c.bar.one_bar = true;
        c.general.clock = Clock::H24;
        c.general.name = "Ola".into();
        let (order, disabled) = (c.bar.order.clone(), c.bar.disabled.clone());
        c.reset_taskbar_settings();
        assert_eq!((c.bar.order.clone(), c.bar.disabled.clone()), (order, disabled));
        assert_eq!(c.bar.pins, Some(vec!["a".to_string()]));
        assert_eq!(c.bar.hidden_apps, ["b"]);
        assert_eq!(c.bar.icons.get("a").map(String::as_str), Some("C:\\x.png"));
        assert_eq!(c.bar.start_pins, Some(vec!["c".to_string()]));
        assert_eq!(c.bar.tray_pins, ["guid:1"]);
        assert_eq!(c.bar.disk, DiskShows::Activity);
        let d = Bar::default();
        assert_eq!(
            (c.bar.hide, c.bar.alignment, c.bar.corner_radius, c.bar.height, c.bar.inner_gap, c.bar.icon_spacing),
            (d.hide, d.alignment, d.corner_radius, d.height, d.inner_gap, d.icon_spacing)
        );
        assert_eq!((c.bar.app_names, c.bar.labels, c.bar.badges, c.bar.previews), (None, true, true, true));
        assert_eq!((c.bar.clock_seconds, c.bar.show_date, c.bar.show_weather, c.bar.order_version), (false, true, true, Some(1)));
        assert!(!c.look.smoked_glass && !c.bar.one_bar, "both new switches reset to off");
        assert_eq!(c.look, Look::default());
        assert_eq!((c.general.clock, c.general.name.as_str()), (Clock::Auto, "Ola"));
    }
    #[test]
    fn new_widgets_come_switched_off_before_the_button_for_the_desktop() {
        let new = [Island::Clock, Island::World, Island::Date, Island::Progress, Island::Weather];
        let c = Config::parse("[bar]\norder_version = 1\norder = [\"apps\", \"pill\", \"status\", \"show-desktop\"]\ndisabled = []\n");
        assert_eq!(c.bar.order.last(), Some(&Island::ShowDesktop));
        assert!(c.bar.shown(Island::ShowDesktop));
        assert!(new.iter().all(|i| c.bar.order.contains(i) && !c.bar.shown(*i)));
        assert!(new.iter().all(|i| !Config::default().bar.shown(*i)));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn system_widgets_come_switched_off() {
        let new = [Island::Battery, Island::TopCpu, Island::TopMemory, Island::Switches, Island::Brightness, Island::Theme, Island::Notifications, Island::Language, Island::Keyboard];
        let c = Config::parse("[bar]\norder_version = 1\norder = [\"apps\", \"weather\", \"show-desktop\"]\ndisabled = []\n");
        assert_eq!(c.bar.order.last(), Some(&Island::ShowDesktop));
        assert!(new.iter().all(|i| c.bar.order.contains(i) && !c.bar.shown(*i)));
        assert!(new.iter().all(|i| !Config::default().bar.shown(*i)));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn service_widgets_come_switched_off() {
        let mut c = Config::parse("[bar]\norder_version = 1\norder = [\"apps\", \"show-desktop\"]\ndisabled = []\n[feeds]\nyoutube = \"@ada\"\n");
        assert!(crate::services::Service::ALL.iter().all(|s| c.bar.order.contains(&s.island()) && !c.bar.shown(s.island())));
        c.widgets.set_bare(Island::Stripe, true);
        assert_eq!((c.feeds.youtube.as_str(), c.widgets.bare.as_slice()), ("@ada", &[Island::Stripe][..]));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn account_widgets_come_switched_off() {
        let c = Config::parse("[bar]\norder_version = 1\norder = [\"apps\", \"show-desktop\"]\ndisabled = []\n[widgets]\nclaude = \"rings\"\n");
        assert!([Island::Claude, Island::Chatgpt, Island::Inbox].iter().all(|i| c.bar.order.contains(i) && !c.bar.shown(*i)));
        assert_eq!((c.widgets.claude, c.widgets.chatgpt), (PlanLook::Rings, PlanLook::Full));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn file_widgets_come_switched_off() {
        let new = [Island::Recent, Island::Bin, Island::Search, Island::Capture, Island::Coin, Island::Leetcode];
        let c = Config::parse("[bar]\norder_version = 1\norder = [\"apps\", \"show-desktop\"]\ndisabled = []\n[widgets]\ncoin = \"doge\"\n");
        assert!(new.iter().all(|i| c.bar.order.contains(i) && !c.bar.shown(*i)));
        assert_eq!((c.widgets.coin, c.widgets.coin.code()), (Coin::Doge, "DOGE"));
        assert_eq!(c.bar.order.last(), Some(&Island::ShowDesktop));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn money_is_exchanged_for_another_kind() {
        let c = Config::parse("[widgets]\nmoney_from = \"pkr\"\nmoney_to = \"pkr\"\n");
        assert_eq!((c.widgets.money_from, c.widgets.money_to), (Money::Pkr, Money::Eur));
        let c = Config::parse("[widgets]\nmoney_from = \"eur\"\n");
        assert_eq!((c.widgets.money_from, c.widgets.money_to), (Money::Eur, Money::Usd));
        assert!(!c.bar.shown(Island::Currency) && c.bar.order.contains(&Island::Currency));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn one_switch_always_stays() {
        let mut w = Widgets::default();
        w.toggle_switch(Switch::Wifi);
        w.toggle_switch(Switch::Bluetooth);
        assert_eq!(w.switches, [Switch::Bluetooth]);
        let c = Config::parse("[widgets]\nswitches = [\"quiet\", \"wifi\", \"quiet\"]\n");
        assert_eq!(c.widgets.switches, [Switch::Wifi, Switch::Quiet]);
        assert_eq!(Config::parse("[widgets]\nswitches = []\n").widgets, Widgets::default());
    }
    #[test]
    fn there_are_one_to_three_cities() {
        let mut w = Widgets::default();
        assert_eq!(w.cities, [City::London, City::NewYork, City::Tokyo]);
        w.toggle_city(City::Karachi);
        assert_eq!(w.cities, [City::NewYork, City::Tokyo, City::Karachi]);
        for city in [City::NewYork, City::Tokyo, City::Karachi] {
            w.toggle_city(city);
        }
        assert_eq!(w.cities, [City::Karachi], "the last one stays");
        let c = Config::parse("[widgets]\ncities = [\"new-york\", \"new-york\", \"paris\", \"delhi\", \"dubai\"]\n");
        assert_eq!(c.widgets.cities, [City::NewYork, City::Paris, City::Delhi]);
        assert_eq!(Config::parse("[widgets]\ncities = []\n").widgets, Widgets::default());
    }
    #[test]
    fn periods_go_by() {
        assert_eq!(Period::Day.gone(Date::new(2026, 7, 1).at(12 * 60)), 0.5);
        assert_eq!(Period::Month.gone(Date::new(2026, 6, 16).at(0)), 0.5);
        let (first, last) = (Date::new(2026, 1, 1).at(0), Date::new(2026, 12, 31).at(23 * 60 + 59));
        for p in Period::ALL {
            assert_eq!(p.gone(first), 0.0, "{p:?}");
            assert!(p.gone(last) > 0.99 && p.gone(last) <= 1.0, "{p:?}");
        }
    }
    #[test]
    fn seconds_count_only_where_they_are_shown() {
        let mut c = Config::default();
        c.widgets.clock_seconds = true;
        assert!(!c.counts_seconds(true, false), "that clock is not on the bar");
        assert!(c.counts_seconds(false, true), "the gallery shows it");
        c.bar.set_shown(Island::Clock, true);
        assert!(c.counts_seconds(true, false) && !c.counts_seconds(false, false));
        c.widgets.clock_seconds = false;
        assert!(!c.counts_seconds(true, true));
        c.bar.clock_seconds = true;
        assert!(c.counts_seconds(true, false));
    }
    #[test]
    fn app_names_and_labels_say_the_same_thing() {
        let c = Config::parse("[bar]\norder_version = 1\napp_names = \"always\"\nlabels = false\n");
        assert_eq!((c.bar.names(), c.bar.labels), (AppNames::Always, true));
        let c = Config::parse("[bar]\norder_version = 1\napp_names = \"never\"\nlabels = true\n");
        assert_eq!((c.bar.names(), c.bar.labels), (AppNames::Never, false));
        let c = Config::parse("[bar]\norder_version = 1\nlabels = false\n");
        assert_eq!((c.bar.app_names, c.bar.names(), c.bar.labels), (None, AppNames::Never, false));
    }
}
