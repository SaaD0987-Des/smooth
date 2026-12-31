//! Settings. Each page is a list of rows; every change applies at once.
use super::bar::{limit, utc};
use super::gallery;
use super::welcome::mark;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::*;
use smooth_core::date::minutes;
use smooth_core::i18n::{plural, tr};
use smooth_core::release::Version;
use smooth_core::services::Service;
use smooth_core::usage::seats;
use smooth_core::{rect, Rect};
use std::rc::Rc;

pub const W: f32 = 880.0;
pub const H: f32 = 620.0;
const NAV: f32 = 216.0;
const ROW_PAD: f32 = 16.0;
const ROW_RADIUS: f32 = 14.0;

fn page(p: Page) -> (char, &'static str) {
    match p {
        Page::General => (g::SETTINGS, tr("General")),
        Page::Look => (g::BRUSH, tr("Appearance")),
        Page::Bar => (g::APPS, tr("Bar")),
        Page::Widgets => (g::WINDOW, tr("Widgets")),
        Page::Taskbar => (g::SCREEN, tr("Taskbar")),
        Page::Home => (g::HOME, tr("Home panel")),
        Page::Search => (g::SEARCH, tr("Start and search")),
        Page::Alerts => (g::BELL, tr("Notifications")),
        Page::Keys => (g::KEYBOARD, tr("Shortcuts")),
        Page::Ai => (g::BOLT, tr("AI limits")),
        Page::Feeds => (g::GLOBE, tr("Weather and accounts")),
        Page::Privacy => (g::SHIELD, tr("Privacy")),
        Page::About => (g::INFO, tr("About")),
    }
}

pub fn draw(ui: &mut Ui, p: Page) {
    let c = ui.c;
    let mut a = ui.p.area();
    let mut nav = a.cut_left(NAV).inset(12.0, 14.0);
    let mut top = nav.cut_top(46.0);
    top.cut_left(8.0);
    mark(ui, top.cut_left(22.0).center(20.0, 20.0));
    top.cut_left(10.0);
    ui.text(smooth_core::APP, top, 15.0, 600, c.text);
    nav.cut_top(6.0);
    for x in Page::ALL {
        let r = nav.cut_top(40.0).inset(0.0, 1.5);
        let on = x == p;
        let (gl, name) = page(x);
        if on {
            ui.out.ring = Some((r, 12.0));
        }
        ui.spot(r, name, 12.0, Act::Open(What::Settings(x))).role = Role::Radio(on);
        let mut q = r.inset(11.0, 0.0);
        ui.p.icon(gl, q.cut_left(18.0), 15.0, if on { c.accent } else { c.dim });
        q.cut_left(11.0);
        ui.text(name, q, 13.0, if on { 600 } else { 400 }, c.text);
        if x == Page::About && ui.st.update.newer().is_some() {
            ui.p.circle(r.right() - 14.0, r.cy(), 3.5, c.accent);
        }
    }
    ui.p.fill(rect(a.x, a.y + 16.0, 1.0, a.h - 32.0), 0.0, c.line);
    let mut a = a.inset(26.0, 16.0);
    let mut head = a.cut_top(42.0);
    ui.icon_button(head.cut_right(34.0).center(32.0, 32.0), g::CLOSE, tr("Close"), Act::Close);
    ui.text(page(p).1, head, 20.0, 600, c.text);
    a.cut_top(8.0);
    // Measure the page by laying it out without painting.
    let h = {
        let mut l = List { ui, a: rect(0.0, 0.0, a.w, 1e5), dry: true };
        rows(&mut l, p);
        1e5 - l.a.h
    };
    ui.out.body = Some((a, h + 12.0));
}

pub fn body(ui: &mut Ui, p: Page) {
    let a = ui.p.area();
    rows(&mut List { ui, a, dry: false }, p);
}

struct List<'u, 'a, 'p> {
    ui: &'u mut Ui<'a, 'p>,
    a: Rect,
    dry: bool,
}

type Pick<'x> = (&'x str, bool, Change);

impl List<'_, '_, '_> {
    fn section(&mut self, s: &str) {
        self.a.cut_top(8.0);
        let r = self.a.cut_top(28.0);
        if !self.dry {
            self.ui.text(s, r.inset(4.0, 0.0), 12.5, 600, self.ui.c.dim);
        }
    }
    /// Inline controls use the padded content area. A switch uses the entire card.
    fn row(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        self.card(title, sub, ctl).map(|r| r.inset(ROW_PAD, 0.0))
    }
    fn card(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        let r = self.a.cut_top(if sub.is_empty() { 50.0 } else { 62.0 }).inset(0.0, 3.0);
        if self.dry {
            return None;
        }
        let c = self.ui.c;
        self.ui.p.fill(r, ROW_RADIUS, c.card);
        let q = r.inset(ROW_PAD, 0.0);
        let w = q.w - ctl - 14.0;
        if sub.is_empty() {
            self.ui.text(title, rect(q.x, q.y, w, q.h), 13.5, 400, c.text);
        } else {
            self.ui.text(title, rect(q.x, q.y + 9.0, w, 20.0), 13.5, 400, c.text);
            self.ui.text(sub, rect(q.x, q.y + 29.0, w, 18.0), 12.0, 400, c.faint);
        }
        Some(r)
    }
    fn toggle(&mut self, title: &str, sub: &str, on: bool, f: fn(&mut Config)) {
        self.switch(title, sub, on, Act::Set(Rc::new(f)));
    }
    fn switch(&mut self, title: &str, sub: &str, on: bool, act: Act) {
        if let Some(r) = self.card(title, sub, 44.0) {
            self.ui.toggle(r, ROW_PAD, ROW_RADIUS, on, title, act);
        }
    }
    fn pick(&mut self, title: &str, sub: &str, items: &[Pick]) {
        self.choose(title, sub, &items.iter().map(|(l, on, f)| (l.to_string(), *on, Act::Set(f.clone()))).collect::<Vec<_>>());
    }
    fn choose(&mut self, title: &str, sub: &str, items: &[(String, bool, Act)]) {
        let w = items.iter().map(|i| self.ui.p.measure(&i.0, 12.5, 600)).fold(0.0, f32::max) + 26.0;
        let w = (w * items.len() as f32).min((self.a.w - 2.0 * ROW_PAD) * 0.62);
        let Some(q) = self.row(title, sub, w) else { return };
        let r = rect(q.right() - w, q.cy() - 17.0, w, 34.0);
        let from = self.ui.out.spots.len();
        self.ui.segments(r, items);
        // Whoever cannot see the row hears which one it is.
        self.ui.out.spots[from..].iter_mut().for_each(|s| s.detail = title.into());
    }
    /// A choice among many, which opens as a menu under the pointer.
    fn select(&mut self, title: &str, sub: &str, label: &str, widest: f32, menu: Menu) {
        let w = (widest + 52.0).min((self.a.w - 2.0 * ROW_PAD) * 0.5);
        let Some(q) = self.row(title, sub, w) else { return };
        let r = rect(q.right() - w, q.cy() - 16.0, w, 32.0);
        self.ui.p.icon(g::DOWN, rect(r.right() - 30.0, r.y, 20.0, r.h), 12.0, self.ui.c.dim);
        self.ui.button(r.inset(0.0, 0.0), None, label, Kind::Normal, Act::Open(What::Menu(menu))).detail = title.into();
    }
    fn button(&mut self, title: &str, sub: &str, label: &str, act: Act) {
        let w = self.ui.p.measure(label, 13.0, 600) + 32.0;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.button(rect(q.right() - w, q.cy() - 16.0, w, 32.0), None, label, Kind::Normal, act).detail =
                [title, sub].iter().filter(|s| !s.is_empty()).map(|s| s.to_string()).collect::<Vec<_>>().join(", ");
        }
    }
    fn field(&mut self, title: &str, sub: &str, f: Field, hint: &str) {
        let w = (self.a.w - 2.0 * ROW_PAD) * 0.36;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.field(rect(q.right() - w, q.cy() - 17.0, w, 34.0), f, hint, None, 13.0);
            if let Some(s) = self.ui.out.spots.last_mut() {
                s.detail = title.into();
            }
        }
    }
    fn note(&mut self, s: &str) {
        let w = self.a.w - 8.0;
        let h = self.ui.p.shared().measure(s, 12.5, 400, Some(w)).1;
        let r = self.a.cut_top(h + 12.0);
        if !self.dry {
            self.ui.para(s, rect(r.x + 4.0, r.y + 4.0, w, h), 12.5, self.ui.c.dim);
        }
    }
    /// A slider with its value in px beside it, like the app icon size.
    fn slider_row(&mut self, title: &str, sub: &str, px: f32, frac: f32, slide: Slide) {
        if let Some(q) = self.row(title, sub, 250.0) {
            let slider = rect(q.right() - 198.0, q.cy() - 14.0, 132.0, 28.0);
            self.ui.slider(slider, frac, None, title, slide);
            let color = self.ui.c.text;
            self.ui.right(&format!("{} px", px.round() as i32), rect(q.right() - 58.0, q.y, 58.0, q.h), 12.5, 400, color);
        }
    }
    /// A slider with its value in percent beside it.
    fn percent_row(&mut self, title: &str, sub: &str, value: f32, frac: f32, slide: Slide) {
        if let Some(q) = self.row(title, sub, 250.0) {
            let slider = rect(q.right() - 198.0, q.cy() - 14.0, 132.0, 28.0);
            self.ui.slider(slider, frac, None, title, slide);
            let color = self.ui.c.text;
            let words = smooth_core::i18n::percent((value * 100.0).round() as i32);
            self.ui.right(&words, rect(q.right() - 58.0, q.y, 58.0, q.h), 12.5, 400, color);
        }
    }
    /// One widget of the bar: drag it by the grip on the left; on the right is what can be changed.
    fn widget_row(&mut self, i: Island) {
        let (title, sub) = (island_name(i), island_sub(i));
        let r = self.a.cut_top(62.0).inset(0.0, 3.0);
        if self.dry {
            return;
        }
        let c = self.ui.c;
        self.ui.p.fill(r, ROW_RADIUS, c.card);
        if self.ui.st.widget_drag == Some(i) {
            self.ui.p.fill(r, ROW_RADIUS, c.accent.alpha(0.18));
        }
        // The grip: six dots in the 44 px handle.
        for dx in [-4.0, 4.0] {
            for dy in [-8.0, 0.0, 8.0] {
                self.ui.p.circle(r.x + 22.0 + dx, r.cy() + dy, 1.8, c.dim);
            }
        }
        let q = rect(r.x + 44.0, r.y, r.w - 44.0 - 44.0 - ROW_PAD - 14.0, r.h);
        self.ui.text(title, rect(q.x, q.y + 9.0, q.w, 20.0), 13.5, 400, c.text);
        self.ui.text(sub, rect(q.x, q.y + 29.0, q.w, 18.0), 12.0, 400, c.faint);
        let more = rect(r.right() - ROW_PAD - 32.0, r.cy() - 16.0, 32.0, 32.0);
        self.ui.icon_button(more, g::MORE, tr("Options"), Act::Open(What::Menu(Menu::Widget(i)))).detail = title.into();
        let handle = rect(r.x, r.y, 44.0, r.h);
        self.ui.spot(handle, title, ROW_RADIUS, Act::None).drag_island = Some(i);
    }
}

macro_rules! picks {
    ($cur:expr, $a:ident . $b:ident; $($label:expr => $val:expr),+ $(,)?) => {
        &[$(($label, $cur == $val, Rc::new(|c: &mut Config| c.$a.$b = $val) as Change)),+]
    };
}

pub fn island_name(i: Island) -> &'static str {
    match i {
        Island::Status => tr("Clock, weather and status"),
        Island::Tray => tr("Tray icons"),
        Island::Pill => tr("Greeting pill"),
        Island::Apps => tr("Start + pinned / open apps"),
        Island::Memory => tr("Memory"),
        Island::Cpu => tr("Processor"),
        Island::Disk => tr("Disks / storage"),
        Island::Network => tr("Network"),
        Island::Ai => tr("AI limits"),
        Island::Github => "GitHub",
        Island::ScreenTime => tr("Screen time"),
        Island::Wallpaper => tr("Wallpaper"),
        Island::Clock => tr("Clock"),
        Island::World => tr("World clocks"),
        Island::Date => tr("Date"),
        Island::Progress => tr("Progress"),
        Island::Weather => tr("Weather"),
        Island::Battery => tr("Battery"),
        Island::TopCpu => tr("Top CPU"),
        Island::TopMemory => tr("Top memory"),
        Island::Switches => tr("Quick switches"),
        Island::Brightness => tr("Brightness"),
        Island::Theme => tr("Dark or light"),
        Island::Notifications => tr("Notifications"),
        Island::Language => tr("Keyboard language"),
        Island::Keyboard => tr("On-screen keyboard"),
        Island::Player => tr("Now playing"),
        Island::Volume => tr("Volume"),
        Island::Microphone => tr("Microphone"),
        Island::Timer => tr("Timer"),
        Island::Focus => tr("Focus rounds"),
        Island::Stopwatch => tr("Stopwatch"),
        Island::Todo => tr("To do"),
        Island::Note => tr("Note"),
        Island::Agenda => tr("Next event"),
        Island::DayLine => tr("Day on a line"),
        Island::Whatsapp => "WhatsApp",
        Island::Currency => tr("Currency"),
        Island::Recent => tr("Recent files"),
        Island::Bin => tr("Recycle bin"),
        Island::Search => tr("Search"),
        Island::Capture => tr("Screenshot"),
        Island::Coin => tr("Crypto"),
        Island::Leetcode => "LeetCode",
        Island::Claude => "Claude",
        Island::Chatgpt => "ChatGPT",
        Island::Inbox => tr("GitHub inbox"),
        Island::Deepseek => Service::Deepseek.name(),
        Island::Stripe => Service::Stripe.name(),
        Island::Polar => Service::Polar.name(),
        Island::Lemon => Service::Lemon.name(),
        Island::Gumroad => Service::Gumroad.name(),
        Island::Youtube => Service::Youtube.name(),
        Island::Plausible => Service::Plausible.name(),
        Island::Datafast => Service::Datafast.name(),
        Island::Dub => Service::Dub.name(),
        Island::Linear => Service::Linear.name(),
        Island::Resend => Service::Resend.name(),
        Island::Paddle => Service::Paddle.name(),
        Island::Dodo => Service::Dodo.name(),
        Island::Shopify => Service::Shopify.name(),
        Island::Instagram => Service::Instagram.name(),
        Island::Supabase => Service::Supabase.name(),
        Island::Revenue => tr("Total revenue"),
        Island::Opencode => "OpenCode",
        Island::ShowDesktop => tr("Show desktop"),
    }
}

pub(super) fn island_sub(i: Island) -> &'static str {
    match i {
        Island::Apps => tr("Start, pinned apps and open windows"),
        Island::Pill => tr("Greeting, music and notifications"),
        Island::Disk => tr("Free space and disk activity"),
        Island::Memory => tr("How much memory is in use"),
        Island::Cpu => tr("How busy the processor is"),
        Island::Status => tr("Time and the quick settings"),
        Island::Ai => tr("Usage limits of your AI accounts"),
        Island::Network => tr("Connection and speed"),
        Island::Github => tr("Your public contributions"),
        Island::ScreenTime => tr("Time spent in each app"),
        Island::Wallpaper => tr("Change the wallpaper"),
        Island::Clock => tr("A clock in four styles"),
        Island::World => tr("The time in up to three cities"),
        Island::Date => tr("Today, the week and the weather"),
        Island::Progress => tr("How much of the day, month or year is over"),
        Island::Weather => tr("The weather in your town"),
        Island::Battery => tr("The charge in five styles"),
        Island::TopCpu => tr("The three apps that work the hardest"),
        Island::TopMemory => tr("The three apps that take the most memory"),
        Island::Switches => tr("Wi-Fi, Bluetooth, sound and Do not disturb"),
        Island::Brightness => tr("A slider for this screen"),
        Island::Theme => tr("Switches Windows between dark and light"),
        Island::Notifications => tr("Unread ones and Do not disturb"),
        Island::Language => tr("A click goes on to the next keyboard layout"),
        Island::Keyboard => tr("Opens the keyboard of Windows"),
        Island::Player => tr("The song, with its buttons"),
        Island::Volume => tr("The volume, and what it plays through"),
        Island::Microphone => tr("Mutes the microphone and the sound for every app"),
        Island::Timer => tr("Starts a timer with one click"),
        Island::Focus => tr("Rounds of focus with breaks in between"),
        Island::Stopwatch => tr("Counts up and keeps every lap"),
        Island::Todo => tr("The next thing to do"),
        Island::Note => tr("The first line of a note; a click opens it"),
        Island::Agenda => tr("What comes next in your calendar"),
        Island::DayLine => tr("Your events and the daylight, from midnight to midnight"),
        Island::Whatsapp => tr("Unread messages, from the notifications of Windows"),
        Island::Currency => tr("What one currency is worth in another"),
        Island::Recent => tr("The files you used last"),
        Island::Bin => tr("What the bin holds, and a button to empty it"),
        Island::Search => tr("Opens the search for apps, files and the web"),
        Island::Capture => tr("Captures the screen, a window or a part of it"),
        Island::Coin => tr("The price of a coin and its last 24 hours"),
        Island::Leetcode => tr("Problems solved and your streak"),
        Island::Claude => tr("The limits of your Claude plan"),
        Island::Chatgpt => tr("Codex limits of your ChatGPT plan"),
        Island::Inbox => tr("Unread notifications, open pull requests and stars"),
        Island::Deepseek => tr("What is left on your DeepSeek account"),
        Island::Stripe | Island::Polar | Island::Gumroad | Island::Paddle | Island::Dodo => tr("Net revenue over the last 30 days"),
        Island::Lemon => tr("Revenue over the last 30 days"),
        Island::Youtube => tr("Subscribers of your channel"),
        Island::Plausible | Island::Datafast => tr("Visitors over the last 7 days"),
        Island::Dub => tr("Clicks on your links over the last 7 days"),
        Island::Linear => tr("Open issues assigned to you"),
        Island::Resend => tr("Emails sent over the last 7 days, and how many arrived"),
        Island::Shopify => tr("Net sales over the last 30 days"),
        Island::Instagram => tr("Followers of your account"),
        Island::Supabase => tr("Requests to your project over the last 7 days"),
        Island::Revenue => tr("What all connected shops made in the last 30 days"),
        Island::Opencode => tr("Tokens used over the last 7 days"),
        Island::Tray => tr("Only while pinned tray icons are running"),
        Island::ShowDesktop => tr("A strip at the edge that shows the desktop"),
    }
}

fn place_pick(l: &mut List, cfg: &Config) {
    l.pick(tr("Place on the screen"), "", picks!(cfg.bar.edge, bar.edge; tr("Bottom") => Edge::Bottom, tr("Top") => Edge::Top));
}

fn alignment_pick(l: &mut List, cfg: &Config) {
    l.pick(tr("Alignment"), "", picks!(cfg.bar.alignment, bar.alignment; tr("Left") => Alignment::Left, tr("Center") => Alignment::Center, tr("Right") => Alignment::Right));
}

fn hide_pick(l: &mut List, cfg: &Config) {
    l.pick(
        tr("Hide by itself"),
        tr("Touch the screen edge to bring it back"),
        picks!(cfg.bar.hide, bar.hide; tr("Never") => Hide::Never, tr("Smart") => Hide::Smart, tr("When in the way") => Hide::Covered, tr("Always") => Hide::Always),
    );
    match cfg.bar.hide {
        Hide::Smart => l.note(tr("The bar hides on a screen while an app is open there, and comes back when they are closed or minimised. Maximised apps use the whole screen.")),
        Hide::Covered => l.note(tr("The bar leaves while a window reaches it. The pill still comes out for notifications, codes and the volume.")),
        Hide::Always => l.note(tr("The pill still comes out for notifications, codes and the volume.")),
        Hide::Never => {}
    }
}

fn corner_rows(l: &mut List, cfg: &Config) {
    l.slider_row(tr("Corner radius"), "", cfg.bar.corner_radius, cfg.bar.corner_radius / 23.0, Slide::CornerRadius);
    l.pick(tr("Presets"), "", picks!(cfg.bar.corner_radius, bar.corner_radius; tr("Square") => 0.0, tr("Soft") => 10.0, tr("Round") => 16.0, tr("Full pill") => 23.0));
}

/// The two kinds of glass only the bar can have, and what can be set about the clear one.
fn bar_glass_rows(l: &mut List, cfg: &Config) {
    l.toggle(tr("Smoked glass"), tr("Dark smoked glass on the bar alone"), cfg.look.smoked_glass, |c| c.look.flip_smoked());
    l.toggle(tr("Liquid glass"), tr("Clear glass on the bar alone, over your sharp wallpaper"), cfg.look.liquid_glass, |c| c.look.flip_liquid());
    if !cfg.look.liquid_glass {
        return;
    }
    if cfg.look.glass == Glass::Solid || !l.ui.st.look.transparency {
        l.note(tr("Liquid glass is clear only while the background is not Solid and the transparency effects of Windows are on."));
        return;
    }
    l.percent_row(tr("Edge bend"), tr("How far the upper and lower edge bend the wallpaper"), cfg.look.liquid_bend, cfg.look.liquid_bend, Slide::LiquidBend);
    l.percent_row(tr("Frost"), tr("How blurred the wallpaper is behind the bar"), cfg.look.liquid_frost, cfg.look.liquid_frost, Slide::LiquidFrost);
    l.percent_row(tr("Glass tint"), tr("How dark the clear glass is"), cfg.look.liquid_tint, cfg.look.liquid_tint / Look::LIQUID_TINT_MAX, Slide::LiquidTint);
}

fn app_names_pick(l: &mut List, cfg: &Config) {
    let now = cfg.bar.names();
    let items = [(tr("Hover"), AppNames::Hover), (tr("Always"), AppNames::Always), (tr("Never"), AppNames::Never)];
    l.choose(tr("App names"), "", &items.into_iter().map(|(n, v)| (n.to_string(), now == v, Act::Set(Rc::new(move |c: &mut Config| c.bar.app_names = Some(v))))).collect::<Vec<_>>());
}

/// Accounts with a button to connect them, and another to let go of them.
fn account_rows(l: &mut List) {
    let st = l.ui.st;
    let ai = &st.cfg.ai;
    let (connect, disconnect) = (tr("Connect account"), tr("Disconnect account"));
    l.section(tr("Connected accounts"));

    if ai.claude && (st.claude_ready || st.found.claude) {
        let now = super::accounts::detail(st, Island::Claude);
        l.button("Claude", if now.is_empty() { tr("Connected: limits update while you use it") } else { &now }, disconnect, Act::Claude(Claude::Off));
    } else {
        // Without Claude Code there may still be the app.
        let way = if st.found.claude && !st.claude_ready { Claude::App } else { Claude::Code };
        l.button("Claude", tr("Reads your limits from Claude Code, never your account"), connect, Act::Claude(way));
    }

    if ai.codex {
        let now = super::accounts::detail(st, Island::Chatgpt);
        l.button("ChatGPT", if now.is_empty() { tr("No limits yet. Codex writes them down while you use it") } else { &now }, disconnect, Act::Set(Rc::new(|c: &mut Config| c.ai.codex = false)));
    } else {
        l.button("ChatGPT", tr("Reads what Codex writes down on this PC, no key needed"), connect, Act::Set(Rc::new(|c: &mut Config| c.ai.codex = true)));
    }

    let why = |t: Trouble| match t {
        Trouble::Key => tr("GitHub does not know this token"),
        Trouble::Scope => tr("This token may not read notifications"),
        Trouble::Silence | Trouble::Missing => tr("GitHub does not answer"),
        Trouble::Vault => tr("Windows did not keep the token"),
    };
    let sub = match &st.hub {
        Hub::On(n) => return l.button(&format!("GitHub · {}", n.login), &super::accounts::detail(st, Island::Inbox), disconnect, Act::HubOff),
        Hub::Failed(t, true) => return l.button("GitHub", why(*t), disconnect, Act::HubOff),
        Hub::Checking => {
            l.row("GitHub", tr("Asking GitHub…"), 0.0);
            return;
        }
        Hub::Failed(t, false) => why(*t),
        Hub::Off => tr("A classic token with only the notifications scope"),
    };
    l.field("GitHub", sub, Field::Token, "ghp_…");
    l.button(tr("Connect GitHub"), tr("The token goes only into the Credential Manager of Windows"), connect, Act::Submit(Field::Token));
    let page = "https://github.com/settings/tokens/new?scopes=notifications&description=Smooth";
    l.button(tr("Create a token"), tr("Opens GitHub with the right box ticked"), tr("Open"), Act::Url(page.into()));
}

/// Which key a service wants.
fn wanted(s: Service) -> &'static str {
    match s {
        Service::Deepseek => tr("Any API key of your account"),
        Service::Stripe => tr("A restricted key with read access to Balance"),
        Service::Polar => tr("An organization token with only the metrics:read scope"),
        Service::Lemon => tr("An API key from the settings of your store"),
        Service::Gumroad => tr("The access token of an application with the view_sales scope"),
        Service::Youtube => tr("A Google API key with the YouTube Data API v3 switched on"),
        Service::Plausible => tr("A Stats API key"),
        Service::Datafast => tr("A website key, which starts with df_"),
        Service::Dub => tr("A key that may read analytics, which needs a Pro plan"),
        Service::Linear => tr("A personal API key that may only read"),
        Service::Resend => tr("A key with full access, as one for sending cannot read"),
        Service::Paddle => tr("An API key with the metrics.read permission"),
        Service::Dodo => tr("An API key from the developer page of Dodo Payments"),
        Service::Shopify => tr("The client ID and the secret of your app, with a colon in between"),
        Service::Instagram => tr("A token from the app dashboard of Meta, good for 60 days"),
        Service::Supabase => tr("A personal access token that may read analytics"),
    }
}

/// The services with a key. A click opens a small form below the row.
fn service_rows(l: &mut List) {
    let st = l.ui.st;
    l.section(tr("Services with a key"));
    for s in Service::ALL {
        let name = s.name();
        let why = |t: Trouble| match t {
            Trouble::Key => tr("{} does not know this key").replace("{}", name),
            Trouble::Scope => tr("This key or plan does not allow it").to_string(),
            Trouble::Missing => tr("No numbers came back. Check the key and the name").to_string(),
            Trouble::Silence => tr("{} does not answer").replace("{}", name),
            Trouble::Vault => tr("Windows did not keep the key").to_string(),
        };
        let (sub, kept) = match st.ties.get(&s) {
            Some(Tie::On(_)) => (super::accounts::detail(st, s.island()), true),
            Some(Tie::Kept) => (tr("Connected. Its numbers come once the widget is on the bar").to_string(), true),
            Some(Tie::Failed(t, kept)) => (why(*t), *kept),
            Some(Tie::Checking) => {
                l.row(name, &tr("Asking {}…").replace("{}", name), 0.0);
                continue;
            }
            None => (island_sub(s.island()).to_string(), false),
        };
        if kept {
            l.button(name, &sub, tr("Disconnect account"), Act::Untie(s));
            continue;
        }
        let open = st.tying == Some(s);
        l.button(name, &sub, if open { tr("Close") } else { tr("Connect account") }, Act::Tie(s));
        if !open {
            continue;
        }
        match s {
            Service::Youtube => l.field(tr("Your channel"), "", Field::Site(s), "@name"),
            Service::Plausible => l.field(tr("Your site"), "", Field::Site(s), "example.com"),
            Service::Shopify => l.field(tr("Your store"), "", Field::Site(s), "name.myshopify.com"),
            Service::Supabase => l.field(tr("Your project"), "", Field::Site(s), "abcdefghijklmnopqrst"),
            _ => {}
        }
        l.field(tr("Your key"), wanted(s), Field::Key(s), &s.hint());
        l.button(tr("Get a key"), tr("Opens the page where keys are made"), tr("Open"), Act::Visit(s.page().into()));
        let title = tr("Connect {} now").replace("{}", name);
        l.button(&title, tr("The key goes only into the Credential Manager of Windows"), tr("Connect account"), Act::Submit(Field::Key(s)));
        l.note(tr("While this is open, nothing you copy is kept in the stash."));
    }
}

fn rows(l: &mut List, p: Page) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    match p {
        Page::General => {
            l.section(tr("Basics"));
            let all = smooth_core::i18n::locales();
            let label = smooth_core::i18n::find(&cfg.general.language).map_or(tr("Auto"), |l| l.name());
            let widest = all.iter().map(|l| l.name()).chain([tr("Auto")]).map(|n| l.ui.p.measure(n, 13.0, 600)).fold(0.0, f32::max);
            l.select(tr("Language"), "", label, widest, Menu::Language);
            l.field(tr("What to call you"), "", Field::Name, st.user.split(' ').next().unwrap_or(""));
            l.pick(tr("Size"), "", picks!(cfg.general.size, general.size; tr("Small") => Size::Small, tr("Normal") => Size::Normal, tr("Large") => Size::Large, tr("Larger") => Size::Larger));
            l.pick(tr("Clock"), "", picks!(cfg.general.clock, general.clock; tr("Automatic") => Clock::Auto, tr("24 h") => Clock::H24, tr("12 h") => Clock::H12));
            l.toggle(tr("Week starts on Monday"), "", cfg.general.week_starts_monday, |c| c.general.week_starts_monday ^= true);
            l.section("Windows");
            l.switch(tr("Start with Windows"), "", st.autostart, Act::Autostart(!st.autostart));
            l.toggle(tr("Replace the taskbar"), tr("The Windows taskbar hides while this runs"), cfg.general.replace_taskbar, |c| c.general.replace_taskbar ^= true);
            l.toggle(tr("Step aside for games"), tr("Hides the bar in full-screen games. Win and Alt+Tab follow your shortcut settings"), cfg.games.step_aside, |c| c.games.step_aside ^= true);
        }
        Page::Look => {
            l.section(tr("Glass"));
            l.pick(tr("Theme"), "", picks!(cfg.look.theme, look.theme; tr("Dark") => Theme::Dark, tr("Light") => Theme::Light, tr("Like Windows") => Theme::Auto));
            l.pick(
                tr("Background"),
                tr("Live blurs what is behind; wallpaper costs less"),
                picks!(cfg.look.glass, look.glass; tr("Live") => Glass::Live, tr("Wallpaper") => Glass::Wallpaper, tr("Solid") => Glass::Solid),
            );
            bar_glass_rows(l, cfg);
            if let Some(q) = l.row(tr("Tint"), tr("How strongly the glass is coloured"), 230.0) {
                let r = rect(q.right() - 220.0, q.cy() - 15.0, 220.0, 30.0);
                l.ui.slider(r, (cfg.look.tint - 0.3) / 0.65, None, tr("Tint"), Slide::Tint);
            }
            accent(l);
            l.field(tr("Typeface"), tr("Name of an installed font; empty for the system one"), Field::Font, "Segoe UI");
            l.section(tr("Motion"));
            l.pick(tr("Character"), "", picks!(cfg.look.style, look.style; tr("Springy") => MotionStyle::Springy, tr("Calm") => MotionStyle::Calm));
            l.pick(tr("Speed"), "", picks!(cfg.look.speed, look.speed; tr("Relaxed") => MotionSpeed::Relaxed, tr("Normal") => MotionSpeed::Normal, tr("Snappy") => MotionSpeed::Snappy));
            l.toggle(tr("Scroll long titles"), "", cfg.look.marquee, |c| c.look.marquee ^= true);
            l.toggle(tr("Colour from the album cover"), "", cfg.look.album_colour, |c| c.look.album_colour ^= true);
            if !st.look.animations {
                l.note(tr("Animation effects are switched off in Windows, so everything appears at once here too."));
            }
        }
        Page::Bar => {
            l.section(tr("Position"));
            place_pick(l, cfg);
            alignment_pick(l, cfg);
            l.toggle(tr("On every screen"), "", cfg.bar.all_screens, |c| c.bar.all_screens ^= true);
            if cfg.bar.all_screens {
                l.pick(
                    tr("Open apps"),
                    tr("On the bar of each screen"),
                    picks!(cfg.bar.apps_on, bar.apps_on; tr("All") => AppsOn::Everywhere, tr("All on main") => AppsOn::MainAndOwn, tr("Only its own") => AppsOn::Own),
                );
            }
            l.toggle(tr("Floating panels"), tr("Open panels without moving the icons on the bar"), cfg.bar.floating_panels, |c| c.bar.floating_panels ^= true);
            l.toggle(tr("One bar"), tr("All widgets on one piece of glass, with thin dividers"), cfg.bar.one_bar, |c| c.bar.one_bar ^= true);
            hide_pick(l, cfg);
            if cfg.bar.hide == Hide::Never {
                l.toggle(tr("Keep space for the bar"), tr("Maximised windows end above it"), cfg.bar.reserve_space, |c| c.bar.reserve_space ^= true);
            }
            l.section(tr("Appearance"));
            corner_rows(l, cfg);
            l.button(tr("Reset corner radius"), "", tr("Reset"), Act::Set(Rc::new(|c: &mut Config| c.bar.corner_radius = 20.0)));
            l.section(tr("Widgets"));
            l.note(tr("Drag islands along the bar to arrange them."));
            l.button(tr("Widgets"), tr("Choose which widgets show, and their order"), tr("Open"), Act::Open(What::Settings(Page::Widgets)));
            l.button(tr("Tray icons"), "", tr("Choose"), Act::Open(What::Quick(Quick::Tray)));
            if cfg.bar.shown(Island::Disk) {
                l.pick(tr("On the disk island"), "", picks!(cfg.bar.disk, bar.disk; tr("Free space") => DiskShows::Free, tr("Activity") => DiskShows::Activity));
            }
            l.section(tr("Apps"));
            l.toggle(tr("Middle-click to close an app"), tr("Closes all its windows instead of opening a new one"), cfg.bar.middle_click_closes, |c| c.bar.middle_click_closes ^= true);
            let size = cfg.bar.icon_size;
            l.slider_row(tr("App icon size"), "", size, (size - Bar::ICON_SIZE_MIN) / (Bar::ICON_SIZE_MAX - Bar::ICON_SIZE_MIN), Slide::IconSize);
            l.toggle(tr("Magnify icons"), "", cfg.bar.magnify, |c| c.bar.magnify ^= true);
            app_names_pick(l, cfg);
            for id in &cfg.bar.hidden_apps {
                let k = id.clone();
                l.button(&st.app_name(id), tr("Hidden from the bar"), tr("Show again"), Act::Set(Rc::new(move |c| c.bar.hidden_apps.retain(|x| *x != k))));
            }
        }
        Page::Widgets => {
            let h = gallery::draw(l.ui, l.a, l.dry);
            l.a.cut_top(h);
            l.section(tr("Order on the bar"));
            l.note(tr("Drag to reorder. This order is the bar order, on both screens."));
            for i in cfg.bar.order.iter().copied().filter(|i| cfg.bar.shown(*i)) {
                l.widget_row(i);
            }
            l.button(tr("Reset widget order"), "", tr("Reset"), Act::Set(Rc::new(|c: &mut Config| c.bar.reset_order())));
            l.note(tr("Removed widgets keep their place and come back where they were."));
        }
        Page::Taskbar => {
            l.section(tr("Position and size"));
            place_pick(l, cfg);
            alignment_pick(l, cfg);
            l.slider_row(tr("Bar height"), "", cfg.bar.height, (cfg.bar.height - 32.0) / 32.0, Slide::BarHeight);
            l.slider_row(tr("Gap above / below apps"), tr("Space between the apps and the top and bottom of the bar"), cfg.bar.inner_gap, cfg.bar.inner_gap / 16.0, Slide::InnerGap);
            let size = cfg.bar.icon_size;
            l.slider_row(tr("App icon size"), "", size, (size - Bar::ICON_SIZE_MIN) / (Bar::ICON_SIZE_MAX - Bar::ICON_SIZE_MIN), Slide::IconSize);
            l.slider_row(tr("Icon spacing"), "", cfg.bar.icon_spacing, cfg.bar.icon_spacing / 20.0, Slide::IconSpacing);
            corner_rows(l, cfg);
            l.section(tr("Behaviour"));
            let smart = cfg.bar.hide == Hide::Smart;
            l.switch(
                tr("Smart auto-hide"),
                tr("The bar hides on a screen while an app is open there"),
                smart,
                Act::Set(Rc::new(move |c: &mut Config| c.bar.hide = if smart { Hide::Never } else { Hide::Smart })),
            );
            hide_pick(l, cfg);
            l.toggle(tr("Keep space for the bar"), tr("Maximised windows end above it; works while the bar never hides"), cfg.bar.reserve_space, |c| c.bar.reserve_space ^= true);
            l.toggle(tr("Floating panels"), tr("Open panels without moving the icons on the bar"), cfg.bar.floating_panels, |c| c.bar.floating_panels ^= true);
            l.toggle(tr("One bar"), tr("All widgets on one piece of glass, with thin dividers"), cfg.bar.one_bar, |c| c.bar.one_bar ^= true);
            l.switch(tr("Start with Windows"), "", st.autostart, Act::Autostart(!st.autostart));
            l.toggle(tr("Replace the taskbar"), tr("The Windows taskbar hides while this runs"), cfg.general.replace_taskbar, |c| c.general.replace_taskbar ^= true);
            l.toggle(tr("Step aside for games"), tr("Hides the bar in full-screen games. Win and Alt+Tab follow your shortcut settings"), cfg.games.step_aside, |c| c.games.step_aside ^= true);
            l.section(tr("Apps"));
            l.toggle(tr("Magnify icons"), "", cfg.bar.magnify, |c| c.bar.magnify ^= true);
            app_names_pick(l, cfg);
            l.toggle(tr("Badges and attention glow"), "", cfg.bar.badges, |c| c.bar.badges ^= true);
            l.toggle(tr("Window previews on hover"), "", cfg.bar.previews, |c| c.bar.previews ^= true);
            l.toggle(tr("Middle-click to close an app"), tr("Closes all its windows instead of opening a new one"), cfg.bar.middle_click_closes, |c| c.bar.middle_click_closes ^= true);
            l.section(tr("Clock and tray"));
            l.pick(tr("Clock"), "", picks!(cfg.general.clock, general.clock; tr("Automatic") => Clock::Auto, tr("24 h") => Clock::H24, tr("12 h") => Clock::H12));
            l.toggle(tr("Show seconds"), "", cfg.bar.clock_seconds, |c| c.bar.clock_seconds ^= true);
            l.toggle(tr("Show date"), "", cfg.bar.show_date, |c| c.bar.show_date ^= true);
            l.toggle(tr("Show weather"), "", cfg.bar.show_weather, |c| c.bar.show_weather ^= true);
            l.button(tr("Tray icons"), "", tr("Choose"), Act::Open(What::Quick(Quick::Tray)));
            let desktop_on = cfg.bar.shown(Island::ShowDesktop);
            let last = cfg.bar.order.iter().filter(|i| cfg.bar.shown(**i)).count() <= 1;
            let desktop_act = if desktop_on && last { Act::None } else { Act::Set(Rc::new(move |c: &mut Config| c.bar.set_shown(Island::ShowDesktop, !desktop_on))) };
            l.switch(tr("Show desktop"), "", desktop_on, desktop_act);
            l.section(tr("Multi-monitor"));
            l.toggle(tr("On every screen"), "", cfg.bar.all_screens, |c| c.bar.all_screens ^= true);
            if cfg.bar.all_screens {
                l.pick(
                    tr("Open apps"),
                    tr("On the bar of each screen"),
                    picks!(cfg.bar.apps_on, bar.apps_on; tr("All") => AppsOn::Everywhere, tr("All on main") => AppsOn::MainAndOwn, tr("Only its own") => AppsOn::Own),
                );
            }
            l.section(tr("Appearance"));
            l.pick(tr("Theme"), "", picks!(cfg.look.theme, look.theme; tr("Dark") => Theme::Dark, tr("Light") => Theme::Light, tr("Like Windows") => Theme::Auto));
            l.pick(
                tr("Background"),
                tr("Live blurs what is behind; wallpaper costs less"),
                picks!(cfg.look.glass, look.glass; tr("Live") => Glass::Live, tr("Wallpaper") => Glass::Wallpaper, tr("Solid") => Glass::Solid),
            );
            bar_glass_rows(l, cfg);
            if let Some(q) = l.row(tr("Tint"), tr("How strongly the glass is coloured"), 230.0) {
                let r = rect(q.right() - 220.0, q.cy() - 15.0, 220.0, 30.0);
                l.ui.slider(r, (cfg.look.tint - 0.3) / 0.65, None, tr("Tint"), Slide::Tint);
            }
            accent(l);
            l.field(tr("Typeface"), tr("Name of an installed font; empty for the system one"), Field::Font, "Segoe UI");
            l.section(tr("Motion"));
            l.pick(tr("Character"), "", picks!(cfg.look.style, look.style; tr("Springy") => MotionStyle::Springy, tr("Calm") => MotionStyle::Calm));
            l.pick(tr("Speed"), "", picks!(cfg.look.speed, look.speed; tr("Relaxed") => MotionSpeed::Relaxed, tr("Normal") => MotionSpeed::Normal, tr("Snappy") => MotionSpeed::Snappy));
            l.section(tr("Reset"));
            l.button(tr("Reset all taskbar settings"), tr("Pins, widget order and your other settings stay"), tr("Reset"), Act::Set(Rc::new(|c: &mut Config| c.reset_taskbar_settings())));
        }
        Page::Home => {
            l.section(tr("What the pill opens"));
            l.toggle(tr("Music"), "", cfg.home.media, |c| c.home.media ^= true);
            l.toggle(tr("Timer and focus"), "", cfg.home.timer, |c| c.home.timer ^= true);
            l.toggle(tr("Stash"), tr("Remembers what you copied"), cfg.home.stash, |c| c.home.stash ^= true);
            l.toggle(tr("To do"), "", cfg.home.todo, |c| c.home.todo ^= true);
            l.toggle(tr("Notifications"), "", cfg.home.notifications, |c| c.home.notifications ^= true);
            l.toggle(tr("Calendar"), "", cfg.home.calendar, |c| c.home.calendar ^= true);
            l.section(tr("Focus"));
            l.pick(tr("Length"), "", picks!(cfg.home.focus_minutes, home.focus_minutes; "15" => 15, "25" => 25, "45" => 45, "60" => 60, "90" => 90));
        }
        Page::Search => {
            l.section(tr("Search"));
            l.pick(
                tr("Search the web with"),
                "",
                picks!(cfg.search.engine, search.engine; "Google" => Engine::Google, "DuckDuckGo" => Engine::DuckDuckGo, "Bing" => Engine::Bing, "Brave" => Engine::Brave),
            );
            l.toggle(tr("Find files"), tr("Uses the index Windows already keeps"), cfg.search.files, |c| c.search.files ^= true);
            l.section(tr("Start"));
            l.toggle(tr("Show recent files"), "", cfg.search.recent, |c| c.search.recent ^= true);
            l.toggle(tr("Show all apps"), tr("Without them only the pinned ones; search still finds everything"), cfg.search.all_apps, |c| c.search.all_apps ^= true);
            l.section(tr("Good to know"));
            l.note(tr("Type a sum to calculate it, “timer 10” to start a timer, “yt”, “gh”, “wiki” or “maps” and a few words to search there."));
        }
        Page::Alerts => {
            l.section(tr("Notifications"));
            l.toggle(tr("Do not disturb"), tr("New ones wait quietly in the home panel"), cfg.alerts.do_not_disturb, |c| c.alerts.do_not_disturb ^= true);
            l.toggle(tr("Show in the pill"), "", cfg.alerts.in_pill, |c| c.alerts.in_pill ^= true);
            l.pick(tr("For how long"), "", picks!(cfg.alerts.seconds, alerts.seconds; tr("4 s") => 4, tr("6 s") => 6, tr("10 s") => 10, tr("20 s") => 20));
            l.toggle(tr("Offer login codes"), tr("A code from a message is one click from the clipboard"), cfg.alerts.codes, |c| c.alerts.codes ^= true);
            l.toggle(tr("Screenshots"), tr("They wait in the pill for a moment, to be dragged where you need them"), cfg.alerts.shots, |c| c.alerts.shots ^= true);
            l.section("T3 Code");
            l.pick(
                tr("Agents"),
                if st.found.t3.is_some() { tr("The pill tells, a click opens the thread") } else { tr("T3 Code is not on this computer") },
                picks!(cfg.alerts.agents, alerts.agents; tr("Off") => Agents::Off, tr("When needed") => Agents::Needed, tr("Also when done") => Agents::All),
            );
            l.section(tr("From other programs"));
            for id in &cfg.alerts.muted {
                let k = id.clone();
                l.button(&st.app_name(id), tr("Muted"), tr("Unmute"), Act::Set(Rc::new(move |c| c.alerts.muted.retain(|x| *x != k))));
            }
            if st.notes_denied {
                l.button(tr("Windows is not sharing notifications"), tr("Allow access in Windows settings"), tr("Open settings"), Act::Url("ms-settings:privacy-notifications".into()));
            }
            l.button(tr("Windows shows its own banners too"), tr("You can switch them off there"), tr("Open settings"), Act::Url("ms-settings:notifications".into()));
        }
        Page::Keys => {
            l.section(tr("Taken over from Windows"));
            l.toggle(tr("Windows key"), tr("Start, Win+1–9, Win+A, Win+N, Win+B, Win+S"), cfg.general.win_key, |c| c.general.win_key ^= true);
            l.toggle("Alt+Tab", tr("Live window switcher; type to filter, Del closes"), cfg.general.alt_tab, |c| c.general.alt_tab ^= true);
            l.toggle(tr("Volume keys"), tr("The pill shows the volume instead of the Windows bubble"), cfg.general.media_keys, |c| c.general.media_keys ^= true);
            l.toggle(
                "Win+V",
                if cfg.feeds.clipboard { tr("What you copied, with pictures and a search") } else { tr("Needs “Remember what I copy”, under Privacy") },
                cfg.general.clips_key,
                |c| c.general.clips_key ^= true,
            );
            l.section(tr("All shortcuts"));
            for (k, t) in [
                ("Win", tr("Start and search")),
                ("Win + 1…9", tr("Open or switch to an app on the bar")),
                ("Win + Shift + 1…9", tr("New window of that app")),
                ("Win + A", tr("Quick settings")),
                ("Win + N", tr("Notifications")),
                ("Win + B", tr("Apps in the background")),
                ("Win + V", tr("What you copied")),
                ("Win + Ctrl + V", tr("Sound")),
                ("Alt + Tab", tr("Switch windows")),
                ("Ctrl + ↵", tr("Open a result as administrator")),
                ("Esc", tr("Close")),
            ] {
                if let Some(q) = l.row(t, "", 190.0) {
                    let w = l.ui.p.measure(k, 12.5, 600) + 20.0;
                    let r = rect(q.right() - w, q.cy() - 13.0, w, 26.0);
                    l.ui.p.fill(r, 8.0, l.ui.c.track);
                    l.ui.center(k, r, 12.5, 600, l.ui.c.dim);
                }
            }
            l.note(tr("While a window that runs as administrator is in front, Windows keeps these keys to itself."));
        }
        Page::Ai => {
            l.section(tr("Where the numbers come from"));
            match st.found.t3 {
                Some(n) => {
                    let sub = format!("{} {}", tr("Found:"), plural(n as u64, "account with limits", "accounts with limits"));
                    l.toggle("T3 Code", &sub, cfg.ai.t3, |c| c.ai.t3 ^= true)
                }
                None => {
                    l.row("T3 Code", tr("Not on this PC. It knows the limits of all accounts you use in it"), 0.0);
                }
            }
            let (now, sub) = match (cfg.ai.claude, st.claude_ready, st.found.claude) {
                (true, true, _) => (Claude::Code, tr("Connected: limits update while you use it")),
                (true, _, true) => (Claude::App, tr("Claude Code also tells when limits start over")),
                (false, _, true) => (Claude::Off, tr("Nothing is read")),
                _ => (Claude::Off, tr("Reads your limits from Claude Code, never your account")),
            };
            let mut ways = vec![(tr("Off"), Claude::Off), (tr("App"), Claude::App), ("Claude Code", Claude::Code)];
            ways.retain(|w| w.1 != Claude::App || st.found.claude);
            l.choose("Claude", sub, &ways.into_iter().map(|(n, c)| (n.to_string(), now == c, Act::Claude(c))).collect::<Vec<_>>());
            l.toggle("Codex", tr("Reads what it writes down on this PC"), cfg.ai.codex, |c| c.ai.codex ^= true);
            for (i, s) in cfg.ai.sources.iter().enumerate() {
                let name = if s.starts_with("https://") { short_url(s) } else { smooth_platform::util::file_stem(s) };
                let sub = match st.found.own.get(i) {
                    Some(0) => tr("No limits in there").to_string(),
                    Some(n) => plural(*n as u64, "account with limits", "accounts with limits"),
                    None => String::new(),
                };
                let gone = s.clone();
                l.button(&name, &sub, tr("Remove"), Act::Set(Rc::new(move |c| c.ai.sources.retain(|x| *x != gone))));
            }
            l.field(tr("Something else"), tr("A JSON file or an https:// address"), Field::Limits, "C:\\…\\limits.json");
            l.button(tr("Example of such a file"), tr("Any program or script can write one"), tr("Copy"), Act::Copy(EXAMPLE.into()));
            if !st.accounts.is_empty() {
                l.section(tr("Accounts"));
                for (p, seat) in st.accounts.iter().zip(seats(&cfg.ai, &st.accounts)) {
                    let used = p.main(cfg.ai.number, utc(st)).map_or(String::new(), |w| limit(&cfg.ai, w.used));
                    let sub = if p.maker == p.name { used } else { format!("{}, {used}", p.maker) };
                    let to = |s: Seat| -> Change {
                        let id = p.id.clone();
                        Rc::new(move |c: &mut Config| {
                            c.ai.accounts.insert(id.clone(), s);
                        })
                    };
                    l.pick(&p.name, &sub, &[(tr("On the bar"), Seat::Bar), (tr("In the panel"), Seat::Panel), (tr("Hidden"), Seat::Hidden)].map(|(n, s)| (n, seat == s, to(s))));
                }
            }
            l.section(tr("On the bar"));
            l.pick(
                tr("How much to show"),
                tr("A click always shows everything"),
                picks!(cfg.ai.detail, ai.detail; tr("Only rings") => Detail::Rings, tr("Numbers") => Detail::Numbers, tr("Names too") => Detail::Names),
            );
            l.pick(tr("Numbers and rings show"), "", picks!(cfg.ai.count, ai.count; tr("What is left") => Count::Left, tr("What is used") => Count::Used));
            l.pick(tr("Which limit"), "", picks!(cfg.ai.number, ai.number; tr("The most used") => Number::Fullest, tr("Session") => Number::Session, tr("Week") => Number::Week));
            let on = cfg.bar.shown(Island::Ai);
            let last = cfg.bar.order.iter().filter(|i| cfg.bar.shown(**i)).count() <= 1;
            let act = if on && last { Act::None } else { Act::Set(Rc::new(move |c: &mut Config| c.bar.set_shown(Island::Ai, !on))) };
            l.switch(tr("Show this island"), "", on, act);
            l.section(tr("Notifications"));
            l.toggle(tr("Tell me about my limits"), tr("When one is nearly used up, and when it is back"), cfg.ai.warn, |c| c.ai.warn ^= true);
        }
        Page::Feeds => {
            account_rows(l);
            service_rows(l);
            l.section(tr("Weather"));
            match &cfg.weather.town {
                Some(t) => l.button(&t.name, &t.region, tr("Remove"), Act::Set(Rc::new(|c| c.weather.town = None))),
                None => {
                    l.field(tr("Town"), tr("Weather comes from Open-Meteo once you choose one"), Field::Town, tr("Search for a town"));
                    for t in st.towns.iter().take(6) {
                        l.button(&t.name, &t.region, tr("Choose"), Act::Town(t.clone()));
                    }
                }
            }
            l.pick(tr("Units"), "", picks!(cfg.weather.units, weather.units; "°C" => Units::Celsius, "°F" => Units::Fahrenheit));
            l.section(tr("Calendars"));
            for (i, u) in cfg.feeds.calendars.iter().enumerate() {
                l.button(
                    &short_url(u),
                    tr("Refreshes every half hour"),
                    tr("Remove"),
                    Act::Set(Rc::new(move |c| {
                        if i < c.feeds.calendars.len() {
                            c.feeds.calendars.remove(i);
                        }
                    })),
                );
            }
            l.field(tr("Add a calendar"), tr("Private .ics address from Google, Outlook or Apple"), Field::Calendar, "https://…");
            l.section(tr("Public profiles"));
            l.field("GitHub", tr("Shows public contributions of this user"), Field::Github, tr("User name"));
            l.field("LeetCode", tr("Shows public statistics of this user"), Field::Leetcode, tr("User name"));
            l.section(tr("Currency"));
            l.button("ExchangeRate-API", tr("Rates for the currency widget, once a day"), tr("Open"), Act::Url("https://www.exchangerate-api.com".into()));
        }
        Page::Privacy => {
            l.section(tr("What stays here"));
            l.note(tr("There is no account and no tracking. Notes, clipboard and screen time live in one folder on this PC and are never sent anywhere."));
            l.note(tr("Login codes are forgotten when Smooth closes, unless you pin one. Notifications are only read while the home panel, the pill or login codes need them."));
            l.toggle(tr("Remember what I copy"), tr("Passwords from password managers are always skipped"), cfg.feeds.clipboard, |c| c.feeds.clipboard ^= true);
            l.section(tr("What goes online"));
            l.note(tr("GitHub is asked for new versions, unless you switch that off. The rest only if you switch it on: weather (Open-Meteo), calendars at the addresses you add, public contributions from GitHub. Web searches open in your browser."));
            l.note(tr("The currency widget asks ExchangeRate-API for rates while it is on the bar."));
            l.note(tr("In the same way the crypto widget asks Binance, and the LeetCode widget asks leetcode.com."));
            l.note(tr("Keys of connected accounts are kept in the Credential Manager of Windows, never in the settings or the stash. The GitHub key is sent only to GitHub."));
            l.note(tr("Every other key is sent only to its own service: once when you connect it, and then while its widget is on the bar."));
            l.note(tr("While the total revenue is on the bar, it asks every connected shop, and ExchangeRate-API for rates."));
            l.button(tr("Your data"), "", tr("Open folder"), Act::Url(smooth_platform::util::data_dir().to_string_lossy().into_owned()));
        }
        Page::About => {
            l.section(smooth_core::APP);
            let u = &st.update;
            let title = format!("{} {}", tr("Version"), Version::own());
            let last = || u.looked.map_or(String::new(), |t| tr("looked at {}").replace("{}", &st.clock(minutes(t))));
            match (&u.stage, u.newer()) {
                (Stage::Fetching(_) | Stage::Ready, _) => drop(l.row(&title, tr("Fetching the new version"), 0.0)),
                (_, Some(r)) => l.button(&title, &tr("Smooth {} is here").replace("{}", &r.version.to_string()), tr("See what is new"), Act::Open(What::Update)),
                (Stage::Looking, _) => drop(l.row(&title, tr("Looking for a new version…"), 0.0)),
                (Stage::Failed(e), _) => l.button(&title, e, tr("Check for updates"), Act::LookForUpdate),
                (Stage::Rest, None) if u.looked.is_some() => l.button(&title, &format!("{} · {}", tr("This is the newest version"), last()), tr("Check for updates"), Act::LookForUpdate),
                (Stage::Rest, None) => l.button(&title, "", tr("Check for updates"), Act::LookForUpdate),
            }
            l.toggle(tr("Look for new versions"), tr("Asks GitHub a few times a day; nothing is installed by itself"), cfg.general.updates, |c| c.general.updates ^= true);
            l.note(tr("Free software under the GPL 3.0 licence. An independent project, not connected with Microsoft."));
            l.button(tr("Quit"), tr("The Windows taskbar comes back at once"), tr("Quit"), Act::Quit);
        }
    }
}

/// Limits from anywhere, in the format of `usage::own`.
const EXAMPLE: &str = r#"{"name": "Budget", "windows": [{"label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200}]}"#;

fn accent(l: &mut List) {
    let st = l.ui.st;
    let cur = st.cfg.look.accent.clone();
    let Some(q) = l.row(tr("Accent"), tr("Automatic follows the wallpaper"), 321.0) else { return };
    let c = l.ui.c;
    let choices = ["", "windows", "#7aa2f7", "#a78bfa", "#f472b6", "#fb7185", "#fb923c", "#facc15", "#4ade80", "#2dd4bf"];
    let mut x = q.right();
    for hex in choices.iter().rev() {
        let r = rect(x - 28.0, q.cy() - 13.0, 26.0, 26.0);
        x -= 31.0;
        let letter = match *hex {
            "" => "A",
            "windows" => "W",
            _ => "",
        };
        let own = st.look.accent.filter(|_| *hex == "windows").map(|c| smooth_core::color::readable(smooth_core::color::rgb(c)));
        let col = own.or(smooth_core::color::Color::parse(hex)).unwrap_or(st.accent);
        l.ui.p.circle(r.cx(), r.cy(), 10.0, col);
        if !letter.is_empty() {
            l.ui.center(letter, r, 11.0, 600, smooth_core::color::rgb(0x101014));
        }
        if *hex == cur {
            l.ui.p.ring(r.cx(), r.cy(), 12.6, 1.8, 1.0, c.text, c.text);
        }
        let v = hex.to_string();
        let name = match *hex {
            "" => tr("Automatic"),
            "windows" => tr("As in Windows"),
            _ => hex,
        };
        l.ui.spot(r, name, 13.0, Act::Set(Rc::new(move |c| c.look.accent = v.clone()))).role = Role::Radio(*hex == cur);
    }
}

fn short_url(u: &str) -> String {
    let host = u.split("//").nth(1).unwrap_or(u).split('/').next().unwrap_or(u);
    format!("{host}/…")
}
