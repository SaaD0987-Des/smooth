//! Services somebody has a key for: what they are called, what they are asked, and what their answers say.
//! Nothing here goes online; whoever calls `read` does the asking.
use crate::config::{Feeds, Island};
use crate::date::Date;
use crate::search::encode;
use serde_json::{json, Value};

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
    pub const ALL: [Service; 11] = [
        Service::Deepseek,
        Service::Stripe,
        Service::Polar,
        Service::Lemon,
        Service::Gumroad,
        Service::Youtube,
        Service::Plausible,
        Service::Datafast,
        Service::Dub,
        Service::Linear,
        Service::Resend,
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
            Service::Lemon | Service::Gumroad | Service::Youtube | Service::Plausible => "",
        }
    }
    /// What a key looks like, for an empty field.
    pub fn hint(self) -> String {
        format!("{}…", self.begins())
    }
    /// Whether this can be one of its keys. It goes into the head of a request, so nothing odd may be in it.
    pub fn fits(self, key: &str) -> bool {
        (8..=2400).contains(&key.len()) && key.bytes().all(|b| b.is_ascii_graphic()) && key.starts_with(self.begins())
    }
    /// The channel or the site its numbers are about. It is no secret and stands in the settings.
    pub fn site(self, f: &Feeds) -> &str {
        match self {
            Service::Youtube => &f.youtube,
            Service::Plausible => &f.plausible,
            _ => "",
        }
    }
    pub fn needs_site(self) -> bool {
        matches!(self, Service::Youtube | Service::Plausible)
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
                let v = get("https://api.lemonsqueezy.com/v1/stores?page%5Bsize%5D=100".into(), None)?;
                let Some(all) = v["data"].as_array() else { return Ok(None) };
                let cents: f64 = all.iter().filter_map(|s| s["attributes"]["thirty_day_revenue"].as_f64()).sum();
                Some(Reading { amount: Amount::Money(cents / 100.0, "USD".into()), more: false, extra: None, line: vec![] })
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
            Service::Lemon => (Amount::Money(912.0, "USD".into()), None, vec![]),
            Service::Stripe | Service::Polar | Service::Gumroad => (Amount::Money(4280.0, "USD".into()), None, line),
            Service::Youtube => (Amount::Count(12_400), None, vec![]),
            Service::Plausible | Service::Datafast | Service::Dub => (Amount::Count(3160), None, line[7..].to_vec()),
            Service::Linear => (Amount::Count(9), Some(3), vec![]),
            Service::Resend => (Amount::Count(640), Some(631), line[7..].to_vec()),
        };
        Reading { amount, more: false, extra, line }
    }
}

/// Whether a text is a key to one of them, as far as that can be seen. Such a thing is never kept with what was copied.
pub fn is_key(s: &str) -> bool {
    const BEGIN: [&str; 14] = ["sk-", "rk_live_", "rk_test_", "sk_live_", "sk_test_", "polar_oat_", "polar_pat_", "lin_api_", "re_", "df_", "dft_", "dub_", "AIza", "ghp_"];
    let s = s.trim();
    s.len() >= 24 && s.bytes().all(|b| b.is_ascii_graphic()) && BEGIN.iter().any(|b| s.starts_with(b))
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
        let lemon = r#"{"data":[{"attributes":{"thirty_day_revenue":999}},{"attributes":{"thirty_day_revenue":1}}]}"#;
        assert_eq!(count(run(Service::Lemon, "", &[lemon]).0).0, Amount::Money(10.0, "USD".into()));
        let sale = |refunded: bool, day: &str| format!(r#"{{"created_at":"{day}T10:00:00Z","price":1000,"gumroad_fee":150,"refunded":{refunded}}}"#);
        let one = format!(r#"{{"next_page_key":"k 1","sales":[{},{}]}}"#, sale(false, "2026-12-24"), sale(true, "2026-12-24"));
        let two = format!(r#"{{"sales":[{},{}]}}"#, sale(false, "2026-12-01"), sale(false, "2026-10-01"));
        let (r, asked) = run(Service::Gumroad, "", &[&one, &two]);
        assert_eq!(count(r), (Amount::Money(17.0, "USD".into()), None, false));
        assert!(asked[1].url.contains("&page_key=k"));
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
