//! Parsers for the few things that come from the network, and for Steam's own files.
use crate::date::Date;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Town {
    pub name: String,
    pub region: String,
    pub lat: f64,
    pub lon: f64,
}

/// Open-Meteo's geocoding answer: every town of that name, so the user can pick.
pub fn towns(json: &str) -> Vec<Town> {
    let v: Value = serde_json::from_str(json).unwrap_or_default();
    let s = |x: &Value, k: &str| x.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    v["results"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|t| {
            let region = [s(t, "admin1"), s(t, "country")].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(", ");
            Some(Town { name: s(t, "name"), region, lat: t["latitude"].as_f64()?, lon: t["longitude"].as_f64()? })
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sky {
    Clear,
    Partly,
    Cloudy,
    Fog,
    Rain,
    Snow,
    Storm,
}

pub fn sky(code: i64) -> Sky {
    match code {
        0 | 1 => Sky::Clear,
        2 => Sky::Partly,
        45 | 48 => Sky::Fog,
        51..=67 | 80..=82 => Sky::Rain,
        71..=77 | 85 | 86 => Sky::Snow,
        95.. => Sky::Storm,
        _ => Sky::Cloudy,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Weather {
    pub temp: f32,
    pub feels: f32,
    pub wind: f32,
    pub humidity: f32,
    pub sky: Sky,
    pub day: bool,
    /// Local hour, temperature, sky, chance of rain.
    pub hours: Vec<(u8, f32, Sky, f32)>,
    /// Date, low, high, sky.
    pub days: Vec<(Date, f32, f32, Sky)>,
    /// Sunrise and sunset of today in minutes after midnight, on the clocks of that place.
    pub sun: Option<(u16, u16)>,
}

pub fn weather(json: &str) -> Option<Weather> {
    let v: Value = serde_json::from_str(json).ok()?;
    let c = v.get("current")?;
    let f = |x: &Value| x.as_f64().unwrap_or(0.0) as f32;
    let now = c["time"].as_str()?;
    let h = &v["hourly"];
    let hours = h["time"]
        .as_array()?
        .iter()
        .enumerate()
        .filter(|(_, t)| t.as_str().is_some_and(|t| t >= now.get(..13).unwrap_or(now)))
        .take(24)
        .filter_map(|(i, t)| Some((t.as_str()?.get(11..13)?.parse().ok()?, f(&h["temperature_2m"][i]), sky(h["weather_code"][i].as_i64()?), f(&h["precipitation_probability"][i]))))
        .collect();
    let d = &v["daily"];
    let days = d["time"]
        .as_array()?
        .iter()
        .enumerate()
        .filter_map(|(i, t)| Some((Date::parse(t.as_str()?)?, f(&d["temperature_2m_min"][i]), f(&d["temperature_2m_max"][i]), sky(d["weather_code"][i].as_i64()?))))
        .collect();
    // Such as `2026-12-24T07:41`.
    let clock = |x: &Value| -> Option<u16> {
        let (h, m) = x.as_str()?.get(11..16)?.split_once(':')?;
        Some(h.parse::<u16>().ok()? * 60 + m.parse::<u16>().ok()?)
    };
    // Far in the north the sun may not rise or set at all.
    let sun = clock(&d["sunrise"][0]).zip(clock(&d["sunset"][0])).filter(|s| s.0 < s.1);
    Some(Weather {
        temp: f(&c["temperature_2m"]),
        feels: f(&c["apparent_temperature"]),
        wind: f(&c["wind_speed_10m"]),
        humidity: f(&c["relative_humidity_2m"]),
        sky: sky(c["weather_code"].as_i64()?),
        day: c["is_day"].as_i64() != Some(0),
        hours,
        days,
        sun,
    })
}

/// A day of a coin: its price now, how much that changed (0.1 is ten percent up), and its way there, 0 to 1.
#[derive(Clone, Debug, PartialEq)]
pub struct CoinDay {
    pub price: f64,
    pub change: f32,
    pub line: Vec<f32>,
}
/// Binance answers with a list of `[time, "open", "high", "low", "close", …]`, oldest first.
pub fn coin(json: &str) -> Option<CoinDay> {
    let v: Value = serde_json::from_str(json).ok()?;
    let all = v.as_array()?;
    let num = |x: &Value, i: usize| -> Option<f64> { x[i].as_str()?.parse().ok() };
    let first = num(all.first()?, 1).filter(|p| *p > 0.0)?;
    let closes: Vec<f64> = all.iter().filter_map(|x| num(x, 4)).collect();
    let price = *closes.last()?;
    let (low, high) = closes.iter().fold((f64::MAX, f64::MIN), |m, c| (m.0.min(*c), m.1.max(*c)));
    let line = closes.iter().map(|c| ((c - low) / (high - low).max(f64::MIN_POSITIVE)) as f32).collect();
    Some(CoinDay { price, change: (price / first - 1.0) as f32, line })
}

/// What somebody has solved on LeetCode, and for how many days in a row they have been at it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Leet {
    pub solved: u32,
    pub easy: u32,
    pub medium: u32,
    pub hard: u32,
    pub streak: u32,
}
/// `today`: in UTC, as LeetCode counts its days.
pub fn leetcode(json: &str, today: Date) -> Option<Leet> {
    let v: Value = serde_json::from_str(json).ok()?;
    let user = &v["data"]["matchedUser"];
    let all = user["submitStatsGlobal"]["acSubmissionNum"].as_array()?;
    let count = |d: &str| all.iter().find(|x| x["difficulty"] == d).and_then(|x| x["count"].as_u64()).unwrap_or(0) as u32;
    // Another JSON text inside: midnight of each day, and how much was handed in.
    let days: Value = serde_json::from_str(user["userCalendar"]["submissionCalendar"].as_str().unwrap_or("{}")).unwrap_or_default();
    let busy = |d: Date| days[d.at(0).to_string()].as_u64().unwrap_or(0) > 0;
    // Today does not break the streak until it is over.
    let start = if busy(today) { 0 } else { 1 };
    let streak = (start..400i64).take_while(|n| busy(today.add(-n))).count() as u32;
    Some(Leet { solved: count("All"), easy: count("Easy"), medium: count("Medium"), hard: count("Hard"), streak })
}

/// What waits for somebody on GitHub.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Inbox {
    pub login: String,
    /// Not more than one page of them, which is 50.
    pub unread: u32,
    pub pulls: u32,
    pub stars: u32,
}
/// From the answer about the account, and the list of unread notifications.
pub fn inbox(account: &str, notes: &str) -> Option<Inbox> {
    let v: Value = serde_json::from_str(account).ok()?;
    let notes: Value = serde_json::from_str(notes).ok()?;
    let me = &v["data"]["viewer"];
    let stars: u64 = me["repositories"]["nodes"].as_array().into_iter().flatten().filter_map(|r| r["stargazerCount"].as_u64()).sum();
    Some(Inbox { login: me["login"].as_str()?.into(), unread: notes.as_array()?.len() as u32, pulls: me["pullRequests"]["totalCount"].as_u64().unwrap_or(0) as u32, stars: stars as u32 })
}
/// Whether a text is a key to somebody's GitHub account. Such a thing is never kept with what was copied.
pub fn is_github_key(s: &str) -> bool {
    let s = s.trim();
    let plain = s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    plain && (36..=255).contains(&s.len()) && ["ghp_", "gho_", "ghu_", "ghs_", "ghr_", "github_pat_"].iter().any(|p| s.starts_with(p))
}

/// What one US dollar is worth in other currencies, by their codes.
pub fn rates(json: &str) -> Option<std::collections::BTreeMap<String, f64>> {
    let v: Value = serde_json::from_str(json).ok()?;
    let out: std::collections::BTreeMap<_, _> = v["rates"].as_object()?.iter().filter_map(|(k, x)| Some((k.clone(), x.as_f64().filter(|x| *x > 0.0)?))).collect();
    (v["result"] == "success" && !out.is_empty()).then_some(out)
}
/// What one unit of a currency is worth in another.
pub fn exchange(rates: &std::collections::BTreeMap<String, f64>, from: &str, to: &str) -> Option<f64> {
    Some(rates.get(to)? / rates.get(from)?)
}

/// The public contributions calendar of a GitHub profile: `(date, level 0-4, count)`, oldest first.
pub fn contributions(html: &str) -> Vec<(Date, u8, u32)> {
    let attr = |tag: &str, k: &str| -> Option<String> {
        let s = tag.find(&format!("{k}=\""))? + k.len() + 2;
        Some(tag[s..].split('"').next()?.to_string())
    };
    let mut counts = std::collections::HashMap::new();
    for t in html.split("<tool-tip").skip(1) {
        let (Some(id), Some(text)) = (attr(t.split('>').next().unwrap_or(""), "for"), t.split('>').nth(1)) else { continue };
        let n = text.trim_start().split(' ').next().unwrap_or("").replace(',', "").parse::<u32>().unwrap_or(0);
        counts.insert(id, n);
    }
    let mut out: Vec<_> = html
        .split("<td")
        .skip(1)
        .filter_map(|t| {
            let tag = t.split('>').next()?;
            let date = Date::parse(&attr(tag, "data-date")?)?;
            let n = attr(tag, "id").and_then(|id| counts.get(&id).copied()).unwrap_or(0);
            Some((date, attr(tag, "data-level")?.parse().ok()?, n))
        })
        .collect();
    out.sort();
    out
}

/// `"key" "value"` pairs anywhere in a Valve KeyValues file.
pub fn vdf<'a>(text: &'a str, key: &str) -> Vec<&'a str> {
    text.lines()
        .filter_map(|l| {
            let mut q = l.split('"');
            q.next()?;
            let k = q.next()?;
            q.next()?;
            let v = q.next()?;
            k.eq_ignore_ascii_case(key).then_some(v)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn picks_a_london() {
        let t = towns(
            r#"{"results":[{"name":"London","admin1":"England","country":"United Kingdom","latitude":51.5,"longitude":-0.1},{"name":"London","admin1":"Ontario","country":"Canada","latitude":42.9,"longitude":-81.2}]}"#,
        );
        assert_eq!(t[1].region, "Ontario, Canada");
        assert!(towns("{}").is_empty() && towns("x").is_empty());
    }
    #[test]
    fn reads_weather() {
        let w = weather(
            r#"{"current":{"time":"2026-12-24T11:15","temperature_2m":5.1,"apparent_temperature":2.0,"wind_speed_10m":9,"relative_humidity_2m":80,"weather_code":61,"is_day":1},
          "hourly":{"time":["2026-12-24T10:00","2026-12-24T11:00","2026-12-24T12:00"],"temperature_2m":[4,5,6],"weather_code":[3,61,0],"precipitation_probability":[1,2,3]},
          "daily":{"time":["2026-12-24"],"temperature_2m_min":[1],"temperature_2m_max":[7],"weather_code":[95]}}"#,
        )
        .unwrap();
        assert_eq!((w.sky, w.hours.len(), w.hours[0].0, w.days[0].3), (Sky::Rain, 2, 11, Sky::Storm));
        assert!(weather("{}").is_none());
    }
    #[test]
    fn knows_when_the_sun_rises() {
        let json = r#"{"current":{"time":"2026-12-24T11:15","weather_code":0},"hourly":{"time":[]},"daily":{"time":["2026-12-24"],"sunrise":["2026-12-24T07:41"],"sunset":["2026-12-24T15:32"]}}"#;
        assert_eq!(weather(json).unwrap().sun, Some((7 * 60 + 41, 15 * 60 + 32)));
        assert_eq!(weather(&json.replace("sunset", "other")).unwrap().sun, None);
        assert_eq!(weather(&json.replace("T15:32", "T00:00")).unwrap().sun, None);
    }
    #[test]
    fn reads_the_inbox_of_github() {
        let account = r#"{"data":{"viewer":{"login":"ada","pullRequests":{"totalCount":2},"repositories":{"nodes":[{"stargazerCount":5},{"stargazerCount":3}]}}}}"#;
        assert_eq!(inbox(account, r#"[{"id":"1"},{"id":"2"},{"id":"3"}]"#), Some(Inbox { login: "ada".into(), unread: 3, pulls: 2, stars: 8 }));
        assert_eq!(inbox(account, r#"{"message":"no"}"#), None);
        assert_eq!(inbox(r#"{"data":null}"#, "[]"), None);
    }
    #[test]
    fn knows_a_key_of_github() {
        let key = format!("ghp_{}", "a".repeat(36));
        assert!(is_github_key(&key) && is_github_key(&format!(" {key}\n")));
        assert!(!is_github_key("ghp_short") && !is_github_key(&format!("{key} and more")) && !is_github_key(&"a".repeat(40)));
    }
    #[test]
    fn reads_a_day_of_a_coin() {
        let c = coin(r#"[[0,"100","0","0","100"],[1,"0","0","0","120"],[2,"0","0","0","110"]]"#).unwrap();
        assert_eq!((c.price, c.line), (110.0, vec![0.0, 1.0, 0.5]));
        assert!((c.change - 0.1).abs() < 1e-6);
        assert!(coin("[]").is_none() && coin(r#"{"code":-1121}"#).is_none());
    }
    #[test]
    fn reads_what_was_solved() {
        let today = Date::new(2026, 12, 24);
        let calendar = [1, 2, 4].map(|n| format!(r#"\"{}\": 2"#, today.add(-n).at(0))).join(", ");
        let json = format!(
            r#"{{"data":{{"matchedUser":{{"submitStatsGlobal":{{"acSubmissionNum":[{{"difficulty":"All","count":7}},{{"difficulty":"Easy","count":5}},{{"difficulty":"Hard","count":2}}]}},"userCalendar":{{"submissionCalendar":"{{{calendar}}}"}}}}}}}}"#
        );
        assert_eq!(leetcode(&json, today), Some(Leet { solved: 7, easy: 5, medium: 0, hard: 2, streak: 2 }));
        assert_eq!(leetcode(r#"{"data":{"matchedUser":null}}"#, today), None);
    }
    #[test]
    fn reads_rates() {
        let r = rates(r#"{"result":"success","rates":{"USD":1,"EUR":0.5,"PKR":280,"BAD":0}}"#).unwrap();
        assert_eq!((exchange(&r, "USD", "PKR"), exchange(&r, "EUR", "PKR"), exchange(&r, "USD", "BAD")), (Some(280.0), Some(560.0), None));
        assert!(rates(r#"{"result":"error","rates":{"USD":1}}"#).is_none() && rates("x").is_none());
    }
    #[test]
    fn reads_contributions() {
        let h = r#"<td data-date="2026-12-24" id="d-0-1" data-level="3" role="x"></td><td data-date="2026-12-23" id="d-0-0" data-level="0"></td>
          <tool-tip id="t1" for="d-0-1" x>13 contributions on December 24th.</tool-tip><tool-tip for="d-0-0">No contributions on December 23rd.</tool-tip>"#;
        assert_eq!(contributions(h), [(Date::new(2026, 12, 23), 0, 0), (Date::new(2026, 12, 24), 3, 13)]);
    }
    #[test]
    fn reads_steam() {
        assert_eq!(vdf("\"AppState\"\n{\n\t\"appid\"\t\t\"322170\"\n\t\"name\"\t\t\"Geometry Dash\"\n}", "name"), ["Geometry Dash"]);
    }
}
