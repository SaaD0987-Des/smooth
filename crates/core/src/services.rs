//! Services somebody has a key for: what they are called, what they are asked, and what their answers say.
//! Nothing here goes online; whoever calls `read` does the asking.
use crate::config::{Bar, Feeds, Island};
use crate::date::Date;
use crate::feeds::exchange;
use crate::search::encode;
use serde_json::{json, Value};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Service {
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
}

#[derive(Clone, Debug, PartialEq)]
pub enum Amount {
    /// How much, and the code of the currency; empty where nothing has come in yet.
    Money(f64, String),
    Count(u64),
}

/// What a service has said.
#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
    pub amount: Amount,
    /// There is more than was counted.
    pub more: bool,
    /// A part of it: issues in progress, emails that arrived.
    pub extra: Option<u64>,
    /// Day by day, the last one is today.
    pub line: Vec<f32>,
}

/// Something to ask online. The key is only in `head`, never in the address.
#[derive(Clone)]
pub struct Question {
    pub url: String,
    /// JSON to send along.
    pub body: Option<String>,
    pub head: String,
}

const MONTH: i64 = 30;
const WEEK: i64 = 7;
/// How many days a line of revenue has.
const LINE: usize = 14;
/// How many pages of a long list are read. Those of Gumroad are short.
const PAGES: usize = 10;
const SHORT_PAGES: usize = 30;

impl Service {
    pub const ALL: [Service; 16] = [
        Service::Deepseek,
        Service::Stripe,
        Service::Polar,
        Service::Lemon,
        Service::Gumroad,
        Service::Paddle,
        Service::Dodo,
        Service::Shopify,
        Service::Youtube,
        Service::Instagram,
        Service::Plausible,
        Service::Datafast,
        Service::Dub,
        Service::Linear,
        Service::Resend,
        Service::Supabase,
    ];
    pub fn island(self) -> Island {
        match self {
            Service::Deepseek => Island::Deepseek,
            Service::Stripe => Island::Stripe,
            Service::Polar => Island::Polar,
            Service::Lemon => Island::Lemon,
            Service::Gumroad => Island::Gumroad,
            Service::Youtube => Island::Youtube,
            Service::Plausible => Island::Plausible,
            Service::Datafast => Island::Datafast,
            Service::Dub => Island::Dub,
            Service::Linear => Island::Linear,
            Service::Resend => Island::Resend,
            Service::Paddle => Island::Paddle,
            Service::Dodo => Island::Dodo,
            Service::Shopify => Island::Shopify,
            Service::Instagram => Island::Instagram,
            Service::Supabase => Island::Supabase,
        }
    }
    pub fn of(i: Island) -> Option<Service> {
        Service::ALL.into_iter().find(|s| s.island() == i)
    }
    pub fn name(self) -> &'static str {
        match self {
            Service::Deepseek => "DeepSeek",
            Service::Stripe => "Stripe",
            Service::Polar => "Polar",
            Service::Lemon => "Lemon Squeezy",
            Service::Gumroad => "Gumroad",
            Service::Youtube => "YouTube",
            Service::Plausible => "Plausible",
            Service::Datafast => "DataFast",
            Service::Dub => "Dub",
            Service::Linear => "Linear",
            Service::Resend => "Resend",
            Service::Paddle => "Paddle",
            Service::Dodo => "Dodo Payments",
            Service::Shopify => "Shopify",
            Service::Instagram => "Instagram",
            Service::Supabase => "Supabase",
        }
    }
    /// What its key is called in the Credential Manager.
    pub fn id(self) -> &'static str {
        match self {
            Service::Deepseek => "deepseek",
            Service::Stripe => "stripe",
            Service::Polar => "polar",
            Service::Lemon => "lemon-squeezy",
            Service::Gumroad => "gumroad",
            Service::Youtube => "youtube",
            Service::Plausible => "plausible",
            Service::Datafast => "datafast",
            Service::Dub => "dub",
            Service::Linear => "linear",
            Service::Resend => "resend",
            Service::Paddle => "paddle",
            Service::Dodo => "dodo-payments",
            Service::Shopify => "shopify",
            Service::Instagram => "instagram",
            Service::Supabase => "supabase",
        }
    }
    /// Where keys are made.
    pub fn page(self) -> &'static str {
        match self {
            Service::Deepseek => "https://platform.deepseek.com/api_keys",
            Service::Stripe => "https://dashboard.stripe.com/apikeys",
            Service::Polar => "https://polar.sh/dashboard",
            Service::Lemon => "https://app.lemonsqueezy.com/settings/api",
            Service::Gumroad => "https://gumroad.com/settings/advanced",
            Service::Youtube => "https://console.cloud.google.com/apis/credentials",
            Service::Plausible => "https://plausible.io/settings/api-keys",
            Service::Datafast => "https://datafa.st/dashboard",
            Service::Dub => "https://app.dub.co/settings/tokens",
            Service::Linear => "https://linear.app/settings/account/security",
            Service::Resend => "https://resend.com/api-keys",
            Service::Paddle => "https://vendors.paddle.com/authentication-v2",
            Service::Dodo => "https://app.dodopayments.com/developer/api-keys",
            Service::Shopify => "https://dev.shopify.com/dashboard",
            Service::Instagram => "https://developers.facebook.com/apps",
            Service::Supabase => "https://supabase.com/dashboard/account/tokens",
        }
    }
    /// Where a click on the widget leads.
    pub fn home(self) -> &'static str {
        match self {
            Service::Deepseek => "https://platform.deepseek.com/usage",
            Service::Stripe => "https://dashboard.stripe.com",
            Service::Polar => "https://polar.sh/dashboard",
            Service::Lemon => "https://app.lemonsqueezy.com/dashboard",
            Service::Gumroad => "https://gumroad.com/dashboard",
            Service::Youtube => "https://studio.youtube.com",
            Service::Plausible => "https://plausible.io/sites",
            Service::Datafast => "https://datafa.st/dashboard",
            Service::Dub => "https://app.dub.co",
            Service::Linear => "https://linear.app",
            Service::Resend => "https://resend.com/emails",
            Service::Paddle => "https://vendors.paddle.com",
            Service::Dodo => "https://app.dodopayments.com",
            Service::Shopify => "https://admin.shopify.com",
            Service::Instagram => "https://www.instagram.com",
            Service::Supabase => "https://supabase.com/dashboard",
        }
    }
    /// How its keys begin, where that is known. Of Stripe only the restricted ones are taken.
    fn begins(self) -> &'static str {
        match self {
            Service::Deepseek => "sk-",
            Service::Stripe => "rk_",
            Service::Polar => "polar_",
            Service::Datafast => "df_",
            Service::Dub => "dub_",
            Service::Linear => "lin_api_",
            Service::Resend => "re_",
            Service::Paddle => "pdl_",
            Service::Supabase => "sbp_",
            Service::Lemon | Service::Gumroad | Service::Youtube | Service::Plausible | Service::Dodo | Service::Shopify | Service::Instagram => "",
        }
    }
    /// What a key looks like, for an empty field.
    pub fn hint(self) -> String {
        match self {
            Service::Shopify => "ID:secret".into(),
            _ => format!("{}…", self.begins()),
        }
    }
    /// Whether this can be one of its keys. It goes into the head of a request, so nothing odd may be in it.
    pub fn fits(self, key: &str) -> bool {
        let whole = self != Service::Shopify || key.contains(':') || key.starts_with("shpat_");
        whole && (8..=2400).contains(&key.len()) && key.bytes().all(|b| b.is_ascii_graphic()) && key.starts_with(self.begins())
    }
    /// The channel or the site its numbers are about. It is no secret and stands in the settings.
    pub fn site(self, f: &Feeds) -> &str {
        match self {
            Service::Youtube => &f.youtube,
            Service::Plausible => &f.plausible,
            Service::Shopify => &f.shopify,
            Service::Supabase => &f.supabase,
            _ => "",
        }
    }
    pub fn needs_site(self) -> bool {
        matches!(self, Service::Youtube | Service::Plausible | Service::Shopify | Service::Supabase)
    }
    /// Whether it tells what was sold, and so belongs into the total.
    pub fn sells(self) -> bool {
        matches!(self, Service::Stripe | Service::Polar | Service::Lemon | Service::Gumroad | Service::Paddle | Service::Dodo | Service::Shopify)
    }
    /// Whether something on the bar shows its numbers.
    pub fn asked(self, bar: &Bar) -> bool {
        bar.shown(self.island()) || self.sells() && bar.shown(Island::Revenue)
    }
    /// A pasted address is fine too.
    pub fn set_site(self, f: &mut Feeds, v: &str) {
        let v = v.trim().trim_end_matches('/');
        match self {
            Service::Youtube => {
                let name = v.rsplit(['/', '@']).next().unwrap_or("");
                f.youtube = if name.is_empty() { String::new() } else { format!("@{name}") };
            }
            Service::Plausible => f.plausible = v.trim_start_matches("https://").trim_start_matches("http://").to_string(),
            Service::Shopify => {
                // The secret is sent there, so it can only be an address of Shopify.
                let name = v.trim_start_matches("https://").rsplit("/store/").next().unwrap_or("");
                let name = name.split(['.', '/']).next().unwrap_or("").to_lowercase();
                let plain = !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
                f.shopify = if plain { format!("{name}.myshopify.com") } else { String::new() };
            }
            Service::Supabase => {
                let id = v.trim_start_matches("https://").rsplit("/project/").next().unwrap_or("");
                let id = id.split(['.', '/']).next().unwrap_or("");
                f.supabase = if id.bytes().all(|b| b.is_ascii_alphanumeric()) { id.into() } else { String::new() };
            }
            _ => {}
        }
    }
    fn head(self, key: &str) -> String {
        match self {
            Service::Linear => format!("Authorization: {key}"),
            Service::Youtube => format!("X-Goog-Api-Key: {key}"),
            Service::Lemon => format!("Authorization: Bearer {key}\r\nAccept: application/vnd.api+json"),
            _ => format!("Authorization: Bearer {key}"),
        }
    }
    /// Ask for the numbers. `now`: in UTC. Nothing where the answer has none in it.
    pub fn read<E>(self, key: &str, site: &str, now: i64, mut ask: impl FnMut(&Question) -> Result<String, E>) -> Result<Option<Reading>, E> {
        if self == Service::Shopify {
            return shopify(key, site, now, ask);
        }
        let today = Date::of(now);
        let mut get = |url: String, body: Option<String>| -> Result<Value, E> {
            let text = ask(&Question { url, body, head: self.head(key) })?;
            Ok(serde_json::from_str(&text).unwrap_or_default())
        };
        Ok(match self {
            Service::Deepseek => balance(&get("https://api.deepseek.com/user/balance".into(), None)?),
            Service::Stripe => {
                let from = today.add(1 - MONTH).at(0);
                let (mut rows, mut after, mut more) = (vec![], String::new(), true);
                for _ in 0..PAGES {
                    let v = get(format!("https://api.stripe.com/v1/balance_transactions?limit=100&created%5Bgte%5D={from}{after}"), None)?;
                    let Some(page) = v["data"].as_array() else { return Ok(None) };
                    rows.extend(page.iter().filter_map(stripe_row));
                    match page.last().and_then(|x| x["id"].as_str()).filter(|_| v["has_more"] == true) {
                        Some(id) => after = format!("&starting_after={id}"),
                        None => {
                            more = false;
                            break;
                        }
                    }
                }
                Some(stripe(&rows, today, more))
            }
            Service::Polar => {
                let (from, to) = (today.add(1 - MONTH).key(), today.key());
                let v = get(format!("https://api.polar.sh/v1/metrics/?start_date={from}&end_date={to}&interval=day"), None)?;
                let Some(all) = v["periods"].as_array() else { return Ok(None) };
                let mut days = Days::new(today, MONTH);
                for p in all {
                    if let (Some(d), Some(n)) = (day(&p["timestamp"]), p["net_revenue"].as_f64()) {
                        days.put(d, n / 100.0);
                    }
                }
                Some(days.money("USD", false))
            }
            Service::Lemon => {
                let (mut days, mut more) = (Days::new(today, MONTH), false);
                // The first payment of a subscription is an order, the later ones are only invoices.
                for list in ["orders", "subscription-invoices"] {
                    for n in 1..=PAGES {
                        let v = get(format!("https://api.lemonsqueezy.com/v1/{list}?sort=-createdAt&page%5Bsize%5D=100&page%5Bnumber%5D={n}"), None)?;
                        let Some(page) = v["data"].as_array() else { return Ok(None) };
                        let mut old = false;
                        for a in page.iter().map(|x| &x["attributes"]) {
                            if let Some(d) = day(&a["created_at"]) {
                                old |= !days.put(d, lemon(a));
                            }
                        }
                        if old || n as u64 >= v["meta"]["page"]["lastPage"].as_u64().unwrap_or(1) {
                            break;
                        }
                        more |= n == PAGES;
                    }
                }
                Some(days.money("USD", more))
            }
            Service::Gumroad => {
                let from = today.add(-MONTH).key();
                let (mut days, mut next, mut more) = (Days::new(today, MONTH), String::new(), true);
                for _ in 0..SHORT_PAGES {
                    let v = get(format!("https://api.gumroad.com/v2/sales?after={from}{next}"), None)?;
                    let Some(page) = v["sales"].as_array() else { return Ok(None) };
                    for s in page.iter().filter(|s| s["refunded"] != true && s["chargedback"] != true) {
                        if let (Some(d), Some(price)) = (day(&s["created_at"]), s["price"].as_f64()) {
                            days.put(d, (price - s["gumroad_fee"].as_f64().unwrap_or(0.0)) / 100.0);
                        }
                    }
                    match v["next_page_key"].as_str().filter(|k| !k.is_empty()) {
                        Some(k) => next = format!("&page_key={}", encode(k)),
                        None => {
                            more = false;
                            break;
                        }
                    }
                }
                Some(days.money("USD", more))
            }
            Service::Youtube => {
                let v = get(format!("https://www.googleapis.com/youtube/v3/channels?part=statistics&forHandle={}", encode(site)), None)?;
                let n = v["items"][0]["statistics"]["subscriberCount"].as_str().and_then(|n| n.parse().ok());
                n.map(|n| Reading { amount: Amount::Count(n), more: false, extra: None, line: vec![] })
            }
            Service::Plausible => {
                const URL: &str = "https://plausible.io/api/v2/query";
                let range = [today.add(1 - WEEK).key(), today.key()];
                // Somebody who comes on two days is one visitor of the week, so the days cannot be added up.
                let whole = get(URL.into(), Some(json!({ "site_id": site, "metrics": ["visitors"], "date_range": range }).to_string()))?;
                let Some(n) = whole["results"][0]["metrics"][0].as_u64() else { return Ok(None) };
                let v = get(URL.into(), Some(json!({ "site_id": site, "metrics": ["visitors"], "date_range": range, "dimensions": ["time:day"] }).to_string()))?;
                let mut days = Days::new(today, WEEK);
                for r in v["results"].as_array().into_iter().flatten() {
                    if let (Some(d), Some(n)) = (day(&r["dimensions"][0]), r["metrics"][0].as_f64()) {
                        days.put(d, n);
                    }
                }
                Some(Reading { amount: Amount::Count(n), more: false, extra: None, line: days.line(WEEK as usize) })
            }
            Service::Datafast => {
                let (from, to) = (today.add(1 - WEEK).key(), today.key());
                let v = get(format!("https://datafa.st/api/v1/analytics/timeseries?fields=visitors&interval=day&startAt={from}&endAt={to}"), None)?;
                let Some(n) = v["totals"]["visitors"].as_u64() else { return Ok(None) };
                let mut days = Days::new(today, WEEK);
                for r in v["data"].as_array().into_iter().flatten() {
                    if let (Some(d), Some(n)) = (day(&r["timestamp"]), r["visitors"].as_f64()) {
                        days.put(d, n);
                    }
                }
                Some(Reading { amount: Amount::Count(n), more: false, extra: None, line: days.line(WEEK as usize) })
            }
            Service::Paddle => {
                // It only knows whole days, so today is still missing.
                let (from, to) = (today.add(1 - MONTH).key(), today.key());
                let v = get(format!("https://api.paddle.com/metrics/revenue?from={from}&to={to}"), None)?;
                let (Some(all), Some(code)) = (v["data"]["timeseries"].as_array(), v["data"]["currency_code"].as_str()) else { return Ok(None) };
                let mut days = Days::new(today, MONTH);
                for p in all {
                    if let (Some(d), Some(n)) = (day(&p["timestamp"]), p["amount"].as_str().and_then(|n| n.parse::<f64>().ok())) {
                        days.put(d, n / pieces(code));
                    }
                }
                Some(days.money(code, false))
            }
            Service::Dodo => {
                let from = today.add(1 - MONTH).key();
                let (mut days, mut more) = (Days::new(today, MONTH), true);
                for n in 0..SHORT_PAGES {
                    let v = get(format!("https://live.dodopayments.com/balances/ledger?created_at_gte={from}T00%3A00%3A00Z&page_size=100&page_number={n}"), None)?;
                    let Some(page) = v["items"].as_array() else { return Ok(None) };
                    for x in page {
                        if let (Some(d), Some(n)) = (day(&x["created_at"]), dodo(x)) {
                            days.put(d, n);
                        }
                    }
                    if page.len() < 100 {
                        more = false;
                        break;
                    }
                }
                Some(days.money("USD", more))
            }
            // Asked in a way of its own, above.
            Service::Shopify => None,
            Service::Instagram => {
                let v = get("https://graph.instagram.com/v26.0/me?fields=followers_count".into(), None)?;
                let n = v["followers_count"].as_u64().or(v["data"][0]["followers_count"].as_u64());
                n.map(|n| Reading { amount: Amount::Count(n), more: false, extra: None, line: vec![] })
            }
            Service::Supabase => {
                let v = get(format!("https://api.supabase.com/v1/projects/{}/analytics/endpoints/usage.api-counts?interval=7day", encode(site)), None)?;
                let Some(all) = v["result"].as_array() else { return Ok(None) };
                let (mut days, mut sum) = (Days::new(today, WEEK), 0);
                for r in all {
                    let kinds = ["total_auth_requests", "total_realtime_requests", "total_rest_requests", "total_storage_requests"];
                    let n: u64 = kinds.iter().filter_map(|k| r[*k].as_u64()).sum();
                    sum += n;
                    if let Some(d) = day(&r["timestamp"]) {
                        days.put(d, n as f64);
                    }
                }
                Some(Reading { amount: Amount::Count(sum), more: false, extra: None, line: days.line(WEEK as usize) })
            }
            Service::Dub => {
                let v = get("https://api.dub.co/analytics?event=clicks&groupBy=timeseries&interval=7d".into(), None)?;
                let Some(all) = v.as_array() else { return Ok(None) };
                let clicks: Vec<u64> = all.iter().filter_map(|r| r["clicks"].as_u64()).collect();
                Some(Reading { amount: Amount::Count(clicks.iter().sum()), more: false, extra: None, line: clicks.iter().map(|n| *n as f32).collect() })
            }
            Service::Linear => {
                const QUERY: &str = r#"query { viewer { assignedIssues(first: 250, filter: { state: { type: { nin: ["completed", "canceled", "duplicate"] } } }) { nodes { state { type } } pageInfo { hasNextPage } } } }"#;
                let v = get("https://api.linear.app/graphql".into(), Some(json!({ "query": QUERY }).to_string()))?;
                let all = &v["data"]["viewer"]["assignedIssues"];
                let Some(nodes) = all["nodes"].as_array() else { return Ok(None) };
                let busy = nodes.iter().filter(|n| n["state"]["type"] == "started").count() as u64;
                Some(Reading { amount: Amount::Count(nodes.len() as u64), more: all["pageInfo"]["hasNextPage"] == true, extra: Some(busy), line: vec![] })
            }
            Service::Resend => {
                let mut days = Days::new(today, WEEK);
                let (mut sent, mut arrived, mut after, mut more) = (0, 0, String::new(), true);
                'pages: for _ in 0..PAGES {
                    let v = get(format!("https://api.resend.com/emails?limit=100{after}"), None)?;
                    let Some(page) = v["data"].as_array() else { return Ok(None) };
                    for m in page {
                        // The newest come first, so what follows an old one is older still.
                        if !day(&m["created_at"]).is_some_and(|d| days.put(d, 1.0)) {
                            more = false;
                            break 'pages;
                        }
                        sent += 1;
                        // Only what has arrived can be opened, clicked, or called spam.
                        arrived += matches!(m["last_event"].as_str(), Some("delivered" | "opened" | "clicked" | "complained")) as u64;
                    }
                    match page.last().and_then(|x| x["id"].as_str()).filter(|_| v["has_more"] == true) {
                        Some(id) => after = format!("&after={id}"),
                        None => {
                            more = false;
                            break;
                        }
                    }
                }
                Some(Reading { amount: Amount::Count(sent), more, extra: Some(arrived), line: days.line(WEEK as usize) })
            }
        })
    }
    /// Made-up numbers for the gallery.
    pub fn sample(self) -> Reading {
        let line: Vec<f32> = (0..14).map(|i| 5.0 + (i * 5 % 7) as f32 + i as f32 * 0.4).collect();
        let (amount, extra, line) = match self {
            Service::Deepseek => (Amount::Money(18.4, "USD".into()), None, vec![]),
            Service::Lemon | Service::Paddle | Service::Dodo => (Amount::Money(912.0, "USD".into()), None, line),
            Service::Stripe | Service::Polar | Service::Gumroad | Service::Shopify => (Amount::Money(4280.0, "USD".into()), None, line),
            Service::Youtube | Service::Instagram => (Amount::Count(12_400), None, vec![]),
            Service::Plausible | Service::Datafast | Service::Dub | Service::Supabase => (Amount::Count(3160), None, line[7..].to_vec()),
            Service::Linear => (Amount::Count(9), Some(3), vec![]),
            Service::Resend => (Amount::Count(640), Some(631), line[7..].to_vec()),
        };
        Reading { amount, more: false, extra, line }
    }
}

/// Whether a text is a key to one of them, as far as that can be seen. Such a thing is never kept with what was copied.
pub fn is_key(s: &str) -> bool {
    const BEGIN: [&str; 20] = [
        "sk-",
        "rk_live_",
        "rk_test_",
        "sk_live_",
        "sk_test_",
        "polar_oat_",
        "polar_pat_",
        "lin_api_",
        "re_",
        "df_",
        "dft_",
        "dub_",
        "AIza",
        "ghp_",
        "pdl_",
        "sbp_",
        "shpat_",
        "shpss_",
        "dodo_live_",
        "dodo_test_",
    ];
    let s = s.trim();
    s.len() >= 24 && s.bytes().all(|b| b.is_ascii_graphic()) && BEGIN.iter().any(|b| s.starts_with(b))
}

/// Whether a widget shows a number and the way it took: a service, all shops together, or OpenCode.
pub fn counted(i: Island) -> bool {
    Service::of(i).is_some() || matches!(i, Island::Revenue | Island::Opencode)
}

/// What several shops made together, in dollars if one of them has those. What cannot be exchanged is left out and said so.
pub fn together(shops: &[&Reading], rates: Option<&BTreeMap<String, f64>>) -> Option<Reading> {
    if shops.is_empty() {
        return None;
    }
    let code_of = |r: &Reading| match &r.amount {
        Amount::Money(_, code) => code.clone(),
        Amount::Count(_) => String::new(),
    };
    let codes: Vec<String> = shops.iter().map(|r| code_of(r)).filter(|c| !c.is_empty()).collect();
    let code = codes.iter().find(|c| *c == "USD").or(codes.first()).cloned().unwrap_or_default();
    let (mut sum, mut more, mut line) = (0.0, false, vec![0.0; LINE]);
    for r in shops {
        let Amount::Money(v, from) = &r.amount else { continue };
        let worth = if from.is_empty() || *from == code { Some(1.0) } else { rates.and_then(|x| exchange(x, from, &code)) };
        let Some(worth) = worth else {
            more = true;
            continue;
        };
        sum += v * worth;
        more |= r.more;
        for (a, b) in line.iter_mut().zip(&r.line) {
            *a += b * worth as f32;
        }
    }
    Some(Reading { amount: Amount::Money(sum, code), more, extra: None, line })
}

/// The tokens of the last week, from the sum of each day.
pub fn tokens(all: &[(String, f64)], today: Date) -> Reading {
    let mut days = Days::new(today, WEEK);
    for (d, n) in all {
        if let Some(d) = Date::parse(d) {
            days.put(d, *n);
        }
    }
    Reading { amount: Amount::Count(days.all.iter().sum::<f64>() as u64), more: false, extra: None, line: days.line(WEEK as usize) }
}

/// What is left of an order or an invoice after tax and refunds. A refund gives back its part of the tax too.
fn lemon(a: &Value) -> f64 {
    let paid = matches!(a["status"].as_str(), Some("paid" | "refunded" | "partial_refund"));
    let total = a["total_usd"].as_f64().unwrap_or(0.0);
    // The first invoice of a subscription is there as an order already.
    if !paid || total <= 0.0 || a["test_mode"] == true || a["billing_reason"] == "initial" {
        return 0.0;
    }
    let back = a["refunded_amount_usd"].as_f64().unwrap_or(if a["refunded"] == true { total } else { 0.0 });
    let kept = total - back;
    (kept - a["tax_usd"].as_f64().unwrap_or(0.0) * kept / total) / 100.0
}

/// What an entry of the ledger adds or takes, if it belongs to a sale. Payouts only move money.
fn dodo(x: &Value) -> Option<f64> {
    let sale = matches!(
        x["event_type"].as_str()?,
        "payment" | "refund" | "refund_reversal" | "dispute" | "dispute_reversal" | "tax" | "tax_reversal" | "payment_fees" | "refund_fees" | "refund_fees_reversal" | "dispute_fees"
    );
    let n = x["usd_equivalent_amount"].as_f64()?.abs() / 100.0;
    sale.then_some(if x["is_credit"] == true { n } else { -n })
}

/// An app of one's own gives its ID and its secret for a key that is good for a day. Older apps have a lasting one.
fn shopify<E>(key: &str, site: &str, now: i64, mut ask: impl FnMut(&Question) -> Result<String, E>) -> Result<Option<Reading>, E> {
    const QUERY: &str = "query($q: String!, $a: String) { orders(first: 250, after: $a, query: $q) { nodes { createdAt test currentSubtotalPriceSet { shopMoney { amount currencyCode } } } pageInfo { hasNextPage endCursor } } }";
    let token = match key.split_once(':') {
        Some((id, secret)) => {
            let body = format!("grant_type=client_credentials&client_id={}&client_secret={}", encode(id), encode(secret));
            let head = "Content-Type: application/x-www-form-urlencoded".to_string();
            let text = ask(&Question { url: format!("https://{site}/admin/oauth/access_token"), body: Some(body), head })?;
            let v: Value = serde_json::from_str(&text).unwrap_or_default();
            let Some(t) = v["access_token"].as_str().filter(|t| t.bytes().all(|b| b.is_ascii_graphic())) else { return Ok(None) };
            t.to_string()
        }
        None => key.to_string(),
    };
    let today = Date::of(now);
    let from = format!("created_at:>='{}'", today.add(1 - MONTH).key());
    let (mut days, mut code, mut after, mut more) = (Days::new(today, MONTH), String::new(), Value::Null, true);
    for _ in 0..PAGES {
        let body = json!({ "query": QUERY, "variables": { "q": from, "a": after } }).to_string();
        let text = ask(&Question { url: format!("https://{site}/admin/api/2026-10/graphql.json"), body: Some(body), head: format!("X-Shopify-Access-Token: {token}") })?;
        let v: Value = serde_json::from_str(&text).unwrap_or_default();
        let all = &v["data"]["orders"];
        let Some(page) = all["nodes"].as_array() else { return Ok(None) };
        for o in page.iter().filter(|o| o["test"] != true) {
            let sum = &o["currentSubtotalPriceSet"]["shopMoney"];
            if let (Some(d), Some(n)) = (day(&o["createdAt"]), sum["amount"].as_str().and_then(|n| n.parse::<f64>().ok())) {
                days.put(d, n);
                code = sum["currencyCode"].as_str().unwrap_or("").into();
            }
        }
        if all["pageInfo"]["hasNextPage"] != true {
            more = false;
            break;
        }
        after = all["pageInfo"]["endCursor"].clone();
    }
    Ok(Some(days.money(&code, more)))
}

/// The day of a moment that is written out.
fn day(v: &Value) -> Option<Date> {
    Date::parse(v.as_str()?.get(..10)?)
}

/// Adds up what falls on each of the last days.
struct Days {
    from: Date,
    all: Vec<f64>,
}
impl Days {
    fn new(today: Date, n: i64) -> Days {
        Days { from: today.add(1 - n), all: vec![0.0; n as usize] }
    }
    /// `false` for a day before the first one. Where it is tomorrow already, that counts as today.
    fn put(&mut self, d: Date, v: f64) -> bool {
        let i = d.days() - self.from.days();
        if i < 0 {
            return false;
        }
        let last = self.all.len() - 1;
        self.all[(i as usize).min(last)] += v;
        true
    }
    fn line(&self, n: usize) -> Vec<f32> {
        self.all[self.all.len().saturating_sub(n)..].iter().map(|v| *v as f32).collect()
    }
    fn money(&self, code: &str, more: bool) -> Reading {
        Reading { amount: Amount::Money(self.all.iter().sum(), code.into()), more, extra: None, line: self.line(LINE) }
    }
}

fn balance(v: &Value) -> Option<Reading> {
    let all = v["balance_infos"].as_array()?;
    let of = |x: &Value| Some((x["total_balance"].as_str()?.parse::<f64>().ok()?, x["currency"].as_str()?.to_string()));
    // Somebody may have both kinds, one of them empty.
    let (sum, code) = all.iter().filter_map(of).max_by(|a, b| a.0.total_cmp(&b.0))?;
    Some(Reading { amount: Amount::Money(sum, code), more: false, extra: None, line: vec![] })
}

/// How many of the smallest pieces make one of a currency.
fn pieces(code: &str) -> f64 {
    match code {
        "BIF" | "CLP" | "DJF" | "GNF" | "JPY" | "KMF" | "KRW" | "MGA" | "PYG" | "RWF" | "UGX" | "VND" | "VUV" | "XAF" | "XOF" | "XPF" => 1.0,
        "BHD" | "JOD" | "KWD" | "OMR" | "TND" => 1000.0,
        _ => 100.0,
    }
}
/// The currency, the day and what came of it, for what belongs to sales. Payouts and the like only move money.
fn stripe_row(x: &Value) -> Option<(String, Date, f64)> {
    const SALES: [&str; 7] = ["charge", "refund", "refund_failure", "partial_capture_reversal", "dispute", "dispute_reversal", "fee"];
    if !SALES.contains(&x["reporting_category"].as_str()?) {
        return None;
    }
    let code = x["currency"].as_str()?.to_uppercase();
    let net = x["net"].as_f64()? / pieces(&code);
    Some((code, Date::of(x["created"].as_i64()?), net))
}
/// Different currencies cannot be added up, so the one with the most sales counts.
fn stripe(rows: &[(String, Date, f64)], today: Date, more: bool) -> Reading {
    let often = |code: &str| rows.iter().filter(|r| r.0 == code).count();
    let code = rows.iter().map(|r| r.0.as_str()).max_by_key(|c| (often(c), *c)).unwrap_or("");
    let mut days = Days::new(today, MONTH);
    for r in rows.iter().filter(|r| r.0 == code) {
        days.put(r.1, r.2);
    }
    days.money(code, more)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn today() -> Date {
        Date::new(2026, 12, 24)
    }
    fn run(s: Service, site: &str, answers: &[&str]) -> (Option<Reading>, Vec<Question>) {
        let (mut asked, mut left) = (vec![], answers.iter());
        let r = s.read("secret-key", site, today().at(600), |q| {
            asked.push(q.clone());
            left.next().map(|a| a.to_string()).ok_or(())
        });
        (r.unwrap(), asked)
    }
    fn count(r: Option<Reading>) -> (Amount, Option<u64>, bool) {
        let r = r.unwrap();
        (r.amount, r.extra, r.more)
    }

    #[test]
    fn every_service_has_its_own_widget() {
        for s in Service::ALL {
            assert_eq!(Service::of(s.island()), Some(s));
            assert!(s.page().starts_with("https://") && s.home().starts_with("https://"));
        }
        assert_eq!(Service::of(Island::Cpu), None);
    }
    #[test]
    fn the_key_is_never_in_the_address() {
        for s in Service::ALL {
            let mut asked = vec![];
            let _ = s.read("secret-key", "site", today().at(0), |q| {
                asked.push(q.clone());
                Err::<String, ()>(())
            });
            let q = &asked[0];
            assert!(!q.url.contains("secret-key") && !q.body.as_deref().unwrap_or("").contains("secret-key"), "{s:?}");
            assert!(q.head.contains("secret-key") && q.url.starts_with("https://"), "{s:?}");
        }
    }
    #[test]
    fn answers_without_numbers_say_nothing() {
        for s in Service::ALL {
            assert_eq!(run(s, "site", &["{}", "{}"]).0, None, "{s:?}");
            assert_eq!(run(s, "site", &["not json", ""]).0, None, "{s:?}");
        }
    }
    #[test]
    fn reads_a_balance() {
        let v = r#"{"is_available":true,"balance_infos":[{"currency":"CNY","total_balance":"0.00"},{"currency":"USD","total_balance":"12.50"}]}"#;
        assert_eq!(count(run(Service::Deepseek, "", &[v]).0), (Amount::Money(12.5, "USD".into()), None, false));
    }
    #[test]
    fn adds_up_what_stripe_paid() {
        let at = today().at(60);
        let row = |id: &str, kind: &str, code: &str, net: i64| format!(r#"{{"id":"{id}","reporting_category":"{kind}","currency":"{code}","net":{net},"created":{at}}}"#);
        let one = format!(r#"{{"has_more":true,"data":[{},{}]}}"#, row("a", "charge", "usd", 1000), row("b", "payout", "usd", -9000));
        let two = format!(r#"{{"has_more":false,"data":[{},{}]}}"#, row("c", "refund", "usd", -250), row("d", "charge", "jpy", 500));
        let (r, asked) = run(Service::Stripe, "", &[&one, &two]);
        let r = r.unwrap();
        assert_eq!((r.amount, r.more, r.line.len(), r.line[13]), (Amount::Money(7.5, "USD".into()), false, 14, 7.5));
        assert!(asked[1].url.ends_with("&starting_after=b"));
        assert_eq!(run(Service::Stripe, "", &[r#"{"has_more":false,"data":[]}"#]).0.unwrap().amount, Amount::Money(0.0, String::new()));
    }
    #[test]
    fn says_when_there_is_more_than_it_read() {
        let page = format!(r#"{{"has_more":true,"data":[{{"id":"a","reporting_category":"charge","currency":"usd","net":100,"created":{}}}]}}"#, today().at(60));
        let (r, asked) = run(Service::Stripe, "", &[page.as_str(); PAGES]);
        assert_eq!((count(r), asked.len()), ((Amount::Money(10.0, "USD".into()), None, true), PAGES));
    }
    #[test]
    fn reads_the_other_shops() {
        let polar = r#"{"periods":[{"timestamp":"2026-12-23T00:00:00Z","net_revenue":1200},{"timestamp":"2026-12-24T00:00:00Z","net_revenue":300}]}"#;
        assert_eq!(count(run(Service::Polar, "", &[polar]).0).0, Amount::Money(15.0, "USD".into()));
        let orders = r#"{"data":[{"attributes":{"created_at":"2026-12-24T10:00:00Z","status":"paid","total_usd":1200,"tax_usd":200}}]}"#;
        let first = r#"{"attributes":{"created_at":"2026-12-24T10:00:00Z","status":"paid","billing_reason":"initial","total_usd":1200,"tax_usd":200}}"#;
        let later = r#"{"attributes":{"created_at":"2026-12-20T10:00:00Z","status":"partial_refund","billing_reason":"renewal","total_usd":500,"tax_usd":0,"refunded_amount_usd":100}}"#;
        let (r, asked) = run(Service::Lemon, "", &[orders, &format!(r#"{{"data":[{first},{later}]}}"#)]);
        assert_eq!((count(r), asked.len()), ((Amount::Money(14.0, "USD".into()), None, false), 2));
        let sale = |refunded: bool, day: &str| format!(r#"{{"created_at":"{day}T10:00:00Z","price":1000,"gumroad_fee":150,"refunded":{refunded}}}"#);
        let one = format!(r#"{{"next_page_key":"k 1","sales":[{},{}]}}"#, sale(false, "2026-12-24"), sale(true, "2026-12-24"));
        let two = format!(r#"{{"sales":[{},{}]}}"#, sale(false, "2026-12-01"), sale(false, "2026-10-01"));
        let (r, asked) = run(Service::Gumroad, "", &[&one, &two]);
        assert_eq!(count(r), (Amount::Money(17.0, "USD".into()), None, false));
        assert!(asked[1].url.contains("&page_key=k"));
    }
    #[test]
    fn reads_the_shops_that_came_later() {
        let paddle = r#"{"data":{"timeseries":[{"timestamp":"2026-12-22T00:00:00Z","amount":"1250","count":1},{"timestamp":"2026-12-23T00:00:00Z","amount":"250","count":1}],"currency_code":"EUR"}}"#;
        assert_eq!(count(run(Service::Paddle, "", &[paddle]).0).0, Amount::Money(15.0, "EUR".into()));
        let entry = |kind: &str, credit: bool, n: i64| format!(r#"{{"created_at":"2026-12-24T10:00:00Z","event_type":"{kind}","is_credit":{credit},"usd_equivalent_amount":{n}}}"#);
        let ledger = format!(r#"{{"items":[{},{},{}]}}"#, entry("payment", true, 1000), entry("payment_fees", false, 90), entry("payout", false, 5000));
        assert_eq!(count(run(Service::Dodo, "", &[&ledger]).0), (Amount::Money(9.1, "USD".into()), None, false));
    }
    #[test]
    fn a_shopify_app_first_asks_for_a_key() {
        let orders = r#"{"data":{"orders":{"nodes":[{"createdAt":"2026-12-24T10:00:00Z","test":false,"currentSubtotalPriceSet":{"shopMoney":{"amount":"20.50","currencyCode":"PKR"}}},{"createdAt":"2026-12-24T10:00:00Z","test":true,"currentSubtotalPriceSet":{"shopMoney":{"amount":"9.00","currencyCode":"PKR"}}}],"pageInfo":{"hasNextPage":false}}}}"#;
        let (mut asked, mut left) = (vec![], [r#"{"access_token":"day-key"}"#, orders].into_iter());
        let r = Service::Shopify.read("id:hidden", "ada.myshopify.com", today().at(600), |q| {
            asked.push(q.clone());
            left.next().map(String::from).ok_or(())
        });
        assert_eq!(count(r.unwrap()), (Amount::Money(20.5, "PKR".into()), None, false));
        assert!(asked[0].body.as_deref().unwrap().contains("hidden") && !asked[0].url.contains("hidden"));
        assert!(asked[1].head.ends_with("day-key") && !asked[1].body.as_deref().unwrap().contains("hidden"));
        assert!(Service::Shopify.fits("abc:def123") && !Service::Shopify.fits("abcdef1234"));
    }
    #[test]
    fn a_secret_only_goes_to_an_address_of_shopify() {
        let mut f = Feeds::default();
        for v in ["ada-shop", "https://ada-shop.myshopify.com/", "https://admin.shopify.com/store/ada-shop", "ada-shop.example/x"] {
            Service::Shopify.set_site(&mut f, v);
            assert_eq!(f.shopify, "ada-shop.myshopify.com", "{v}");
        }
        Service::Shopify.set_site(&mut f, "bad@place");
        assert_eq!(f.shopify, "");
        Service::Supabase.set_site(&mut f, "https://supabase.com/dashboard/project/abcdef");
        assert_eq!(f.supabase, "abcdef");
    }
    #[test]
    fn reads_followers_and_requests() {
        assert_eq!(count(run(Service::Instagram, "", &[r#"{"followers_count":321}"#]).0).0, Amount::Count(321));
        let v = r#"{"result":[{"timestamp":"2026-12-24T01:00:00","total_auth_requests":1,"total_realtime_requests":2,"total_rest_requests":3,"total_storage_requests":4}]}"#;
        let r = run(Service::Supabase, "abc", &[v]).0.unwrap();
        assert_eq!((r.amount, r.line.last()), (Amount::Count(10), Some(&10.0)));
        let r = tokens(&[("2026-12-24".into(), 500.0), ("2026-12-23".into(), 100.0), ("2026-11-01".into(), 9.0)], today());
        assert_eq!((r.amount, r.line.len()), (Amount::Count(600), 7));
    }
    #[test]
    fn shops_are_added_up_in_one_currency() {
        let shop = |v: f64, code: &str| Reading { amount: Amount::Money(v, code.into()), more: false, extra: None, line: vec![1.0; LINE] };
        let (a, b) = (shop(5.0, "EUR"), shop(10.0, "USD"));
        let rates: BTreeMap<String, f64> = [("USD".to_string(), 1.0), ("EUR".to_string(), 0.5)].into();
        let r = together(&[&a, &b], Some(&rates)).unwrap();
        assert_eq!((r.amount, r.more, r.line[0]), (Amount::Money(20.0, "USD".into()), false, 3.0));
        let r = together(&[&a, &b], None).unwrap();
        assert_eq!((r.amount, r.more), (Amount::Money(10.0, "USD".into()), true));
        assert_eq!(together(&[], None), None);
    }
    #[test]
    fn reads_visitors_and_followers() {
        let you = r#"{"items":[{"statistics":{"subscriberCount":"12300"}}]}"#;
        assert_eq!(count(run(Service::Youtube, "@ada", &[you]).0).0, Amount::Count(12_300));
        let whole = r#"{"results":[{"metrics":[40],"dimensions":[]}]}"#;
        let days = r#"{"results":[{"metrics":[30],"dimensions":["2026-12-22"]},{"metrics":[20],"dimensions":["2026-12-24"]}]}"#;
        let r = run(Service::Plausible, "ada.example", &[whole, days]).0.unwrap();
        assert_eq!((r.amount, r.line), (Amount::Count(40), vec![0.0, 0.0, 0.0, 0.0, 30.0, 0.0, 20.0]));
        let fast = r#"{"totals":{"visitors":9},"data":[{"timestamp":"2026-12-24T00:00:00Z","visitors":9}]}"#;
        assert_eq!(count(run(Service::Datafast, "", &[fast]).0).0, Amount::Count(9));
        assert_eq!(count(run(Service::Dub, "", &[r#"[{"start":"a","clicks":3},{"start":"b","clicks":4}]"#]).0).0, Amount::Count(7));
    }
    #[test]
    fn reads_issues_and_emails() {
        let v = r#"{"data":{"viewer":{"assignedIssues":{"nodes":[{"state":{"type":"started"}},{"state":{"type":"backlog"}}],"pageInfo":{"hasNextPage":false}}}}}"#;
        assert_eq!(count(run(Service::Linear, "", &[v]).0), (Amount::Count(2), Some(1), false));
        let mail = |day: &str, event: &str| format!(r#"{{"id":"x","created_at":"{day} 10:00:00+00","last_event":"{event}"}}"#);
        let v = format!(r#"{{"has_more":true,"data":[{},{},{}]}}"#, mail("2026-12-24", "opened"), mail("2026-12-20", "bounced"), mail("2026-12-01", "delivered"));
        assert_eq!(count(run(Service::Resend, "", &[&v]).0), (Amount::Count(2), Some(1), false));
    }
    #[test]
    fn knows_what_a_key_looks_like() {
        assert!(Service::Stripe.fits("rk_live_abc123") && !Service::Stripe.fits("sk_live_abc123"), "one that can do everything is refused");
        assert!(!Service::Gumroad.fits("two words here") && !Service::Gumroad.fits("a\r\nX-Other: b"));
        assert!(is_key(&format!(" lin_api_{}\n", "a".repeat(30))) && !is_key("re_store the old one please, thank you") && !is_key("sk-short"));
    }
    #[test]
    fn a_pasted_address_is_a_site_too() {
        let mut f = Feeds::default();
        Service::Youtube.set_site(&mut f, "https://www.youtube.com/@ada/");
        Service::Plausible.set_site(&mut f, " https://ada.example/ ");
        assert_eq!((Service::Youtube.site(&f), Service::Plausible.site(&f)), ("@ada", "ada.example"));
        Service::Youtube.set_site(&mut f, "");
        assert_eq!(Service::Youtube.site(&f), "");
    }
}
