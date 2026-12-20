//! Saving game results and the leaderboard.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use chrono::{Local, NaiveDateTime};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::scoring::Summary;

pub const APP_DIR_NAME: &str = "Note Quiz";
pub const HISTORY_FILE_NAME: &str = "results.json";
const TIME_FORMAT: &str = "%Y-%m-%dT%H:%M:%S";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameRecord {
    /// ISO 8601, local time.
    pub played_at: String,
    pub score: i64,
    pub max_score: i64,
    pub correct: i64,
    pub total: i64,
    pub average_time: f64,
}

impl GameRecord {
    pub fn from_summary(summary: &Summary, played_at: Option<NaiveDateTime>) -> Self {
        let when = played_at.unwrap_or_else(|| Local::now().naive_local());
        GameRecord {
            played_at: when.format(TIME_FORMAT).to_string(),
            score: summary.score,
            max_score: summary.max_score,
            correct: summary.correct,
            total: summary.total,
            average_time: summary.average_time,
        }
    }

    pub fn played_at_datetime(&self) -> Option<NaiveDateTime> {
        parse_time(&self.played_at)
    }
}

fn parse_time(s: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(s, TIME_FORMAT)
        .or_else(|_| NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S%.f"))
        .ok()
}

/// ~/Library/Application Support/Note Quiz/results.json
pub fn default_history_path() -> PathBuf {
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    home.join("Library")
        .join("Application Support")
        .join(APP_DIR_NAME)
        .join(HISTORY_FILE_NAME)
}

fn parse_record(raw: &Value) -> Option<GameRecord> {
    let obj = raw.as_object()?;
    let played_at = obj.get("played_at")?.as_str()?;
    parse_time(played_at)?;
    Some(GameRecord {
        played_at: played_at.to_string(),
        score: obj.get("score")?.as_i64()?,
        max_score: obj.get("max_score")?.as_i64()?,
        correct: obj.get("correct")?.as_i64()?,
        total: obj.get("total")?.as_i64()?,
        average_time: obj.get("average_time")?.as_f64()?,
    })
}

#[derive(Debug)]
pub struct SaveResult {
    pub records: Vec<GameRecord>,
    /// Where the previous file was moved, if it was damaged.
    pub backup: Option<PathBuf>,
}

/// Raw history entries: `Some(vec![])` if the file does not exist, `None` if it exists
/// but is not a valid JSON list. Other read errors are propagated.
fn read_entries(path: &Path) -> io::Result<Option<Vec<Value>>> {
    let raw = match fs::read(path) {
        Ok(raw) => raw,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Some(Vec::new())),
        Err(e) => return Err(e),
    };
    Ok(match serde_json::from_slice::<Value>(&raw) {
        Ok(Value::Array(entries)) => Some(entries),
        _ => None,
    })
}

fn parse_entries(entries: &[Value]) -> Vec<GameRecord> {
    entries.iter().filter_map(parse_record).collect()
}

/// Read the saved games; a missing or unreadable file counts as an empty history.
pub fn load_records(path: &Path) -> Vec<GameRecord> {
    match read_entries(path) {
        Ok(Some(entries)) => parse_entries(&entries),
        _ => Vec::new(),
    }
}

fn backup_path(path: &Path) -> PathBuf {
    let stamp = Local::now().format("%Y%m%d-%H%M%S").to_string();
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("results");
    let ext = path.extension().and_then(|s| s.to_str()).map(|e| format!(".{e}")).unwrap_or_default();
    let mut candidate = path.with_file_name(format!("{stem}.danneggiato-{stamp}{ext}"));
    let mut counter = 1;
    while candidate.exists() {
        candidate = path.with_file_name(format!("{stem}.danneggiato-{stamp}-{counter}{ext}"));
        counter += 1;
    }
    candidate
}

/// Append a game to the history (atomic write) and return all the games.
///
/// Existing entries are written back unchanged, including unrecognized ones.
/// If the file exists but cannot be read as a JSON list, it is moved aside instead
/// of being overwritten.
pub fn save_record(path: &Path, record: &GameRecord) -> io::Result<SaveResult> {
    let mut backup = None;
    let mut entries = match read_entries(path)? {
        Some(entries) => entries,
        None => {
            let target = backup_path(path);
            fs::rename(path, &target)?;
            backup = Some(target);
            Vec::new()
        }
    };
    let mut records = parse_entries(&entries);
    records.push(record.clone());
    entries.push(serde_json::to_value(record).map_err(io::Error::other)?);

    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)?;
    let tmp = parent.join(format!(".results-{}.json", std::process::id()));
    let text = serde_json::to_string_pretty(&entries).map_err(io::Error::other)?;
    let written = fs::write(&tmp, text).and_then(|_| fs::rename(&tmp, path));
    if let Err(e) = written {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(SaveResult { records, backup })
}

/// Leaderboard: highest score first; on a tie, lowest average time, then the oldest game.
pub fn ranking(records: &[GameRecord]) -> Vec<GameRecord> {
    let mut sorted = records.to_vec();
    sorted.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then(a.average_time.total_cmp(&b.average_time))
            .then_with(|| a.played_at.cmp(&b.played_at))
    });
    sorted
}

/// Position (from 1) of `record` in the leaderboard.
pub fn rank_of(records: &[GameRecord], record: &GameRecord) -> usize {
    ranking(records).iter().position(|r| r == record).map_or(0, |i| i + 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn record(score: i64, average_time: f64, day: u32) -> GameRecord {
        let summary = Summary { score, max_score: 4000, correct: 20, total: 20, average_time };
        let when = NaiveDate::from_ymd_opt(2026, 12, day).unwrap().and_hms_opt(10, 0, 0).unwrap();
        GameRecord::from_summary(&summary, Some(when))
    }

    fn tmp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("note-quiz-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn missing_or_corrupt_file_is_empty() {
        let dir = tmp_dir("corrupt");
        let path = dir.join("results.json");
        assert!(load_records(&path).is_empty());
        fs::write(&path, "non e' json").unwrap();
        assert!(load_records(&path).is_empty());
        fs::write(&path, r#"[{"score": "x"}, 3]"#).unwrap();
        assert!(load_records(&path).is_empty());
    }

    #[test]
    fn save_and_reload() {
        let dir = tmp_dir("save");
        let path = dir.join("sub").join("results.json");
        let (first, second) = (record(1000, 1.0, 1), record(3000, 1.0, 2));
        save_record(&path, &first).unwrap();
        let result = save_record(&path, &second).unwrap();
        assert_eq!(result.records, vec![first.clone(), second.clone()]);
        assert!(result.backup.is_none());
        assert_eq!(load_records(&path), vec![first, second]);
    }

    #[test]
    fn ranking_order() {
        let slow = record(2000, 2.0, 1);
        let fast = record(2000, 1.0, 2);
        let best = record(3500, 1.0, 3);
        let worst = record(500, 1.0, 4);
        let records = vec![slow.clone(), fast.clone(), best.clone(), worst.clone()];
        assert_eq!(ranking(&records), vec![best, fast, slow.clone(), worst]);
        assert_eq!(rank_of(&records, &slow), 3);
    }

    #[test]
    fn corrupt_file_is_backed_up_not_overwritten() {
        let dir = tmp_dir("backup");
        let path = dir.join("results.json");
        fs::write(&path, "[{troncato").unwrap();
        let rec = record(1000, 1.0, 1);
        let result = save_record(&path, &rec).unwrap();
        let backup = result.backup.unwrap();
        assert_eq!(fs::read_to_string(backup).unwrap(), "[{troncato");
        assert_eq!(result.records, vec![rec.clone()]);
        assert_eq!(load_records(&path), vec![rec]);
    }

    #[test]
    fn unrecognized_entries_are_preserved() {
        let dir = tmp_dir("unknown");
        let path = dir.join("results.json");
        let unknown = serde_json::json!({"score": "x", "nuovo_campo": 1});
        fs::write(&path, serde_json::to_string(&[&unknown]).unwrap()).unwrap();
        let rec = record(1000, 1.0, 1);
        let result = save_record(&path, &rec).unwrap();
        assert!(result.backup.is_none());
        assert_eq!(result.records, vec![rec]);
        let saved: Vec<Value> = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(saved[0], unknown);
        assert_eq!(saved.len(), 2);
    }
}
