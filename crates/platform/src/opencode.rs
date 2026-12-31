//! What OpenCode has used, from the database it keeps on this computer. Nothing is written there.
use crate::sqlite::Db;
use std::ffi::CStr;
use std::path::PathBuf;

/// It has kept it in different folders over time.
fn database() -> Option<PathBuf> {
    let var = |v: &str| std::env::var_os(v).filter(|p| !p.is_empty()).map(PathBuf::from);
    let own = var("OPENCODE_DB").filter(|p| p.is_absolute());
    let folders = [var("XDG_DATA_HOME"), var("USERPROFILE").map(|p| p.join(r".local\share")), var("LOCALAPPDATA"), var("APPDATA")];
    own.into_iter().chain(folders.into_iter().flatten().map(|d| d.join(r"opencode\opencode.db"))).find(|p| p.is_file())
}

/// The sum of each day, and of a conversation nothing but these numbers. Newer versions have a new table.
const NEW: &CStr = c"
SELECT date(time_created / 1000, 'unixepoch', 'localtime'),
  SUM(coalesce(json_extract(data, '$.tokens.input'), 0) + coalesce(json_extract(data, '$.tokens.output'), 0)
    + coalesce(json_extract(data, '$.tokens.reasoning'), 0) + coalesce(json_extract(data, '$.tokens.cache.read'), 0)
    + coalesce(json_extract(data, '$.tokens.cache.write'), 0))
FROM session_message WHERE time_created >= ?1 GROUP BY 1";
const OLD: &CStr = c"
SELECT date(time_created / 1000, 'unixepoch', 'localtime'),
  SUM(coalesce(json_extract(data, '$.tokens.input'), 0) + coalesce(json_extract(data, '$.tokens.output'), 0)
    + coalesce(json_extract(data, '$.tokens.reasoning'), 0) + coalesce(json_extract(data, '$.tokens.cache.read'), 0)
    + coalesce(json_extract(data, '$.tokens.cache.write'), 0))
FROM message WHERE time_created >= ?1 GROUP BY 1";

/// The tokens of the last `days`, as day and sum. `None` when there is no such database, or one this does not understand.
pub fn tokens(days: i64) -> Option<Vec<(String, f64)>> {
    let db = Db::open(&database()?)?;
    let from = (crate::util::now() - days * 86_400) * 1000;
    let rows = db.rows(NEW, from).filter(|r| !r.is_empty()).or_else(|| db.rows(OLD, from))?;
    let row = |v: Vec<String>| {
        let [day, sum] = <[String; 2]>::try_from(v).ok()?;
        Some((day, sum.parse().ok()?))
    };
    rows.into_iter().map(row).collect()
}
