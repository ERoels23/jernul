use anyhow::Result;
use chrono::{Duration, Local, NaiveDate, Timelike};
use std::path::{Path, PathBuf};

// Hours before this (exclusive) are attributed to the previous calendar day.
const LATE_NIGHT_CUTOFF: u32 = 4;

fn journal_date() -> NaiveDate {
    let now = Local::now();
    if now.hour() < LATE_NIGHT_CUTOFF {
        (now - Duration::days(1)).date_naive()
    } else {
        now.date_naive()
    }
}

pub fn today_monitoring_path(notes_dir: &Path) -> PathBuf {
    notes_dir
        .join("monitoring")
        .join(format!("{}.md", journal_date().format("%Y-%m-%d")))
}

pub fn today_dreams_path(notes_dir: &Path) -> PathBuf {
    notes_dir
        .join("dreams")
        .join(format!("{}.md", Local::now().format("%Y-%m-%d")))
}

pub fn fallback_name() -> String {
    Local::now().format("%Y-%m-%d-%H-%M").to_string()
}

pub fn note_path(notes_dir: &Path, category: &str, name: &str) -> PathBuf {
    notes_dir.join(category).join(format!("{}.md", name))
}

pub fn write_file(path: &Path, content: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, content)?;
    Ok(())
}

pub fn append_to_file(path: &Path, content: &str) -> Result<()> {
    use std::io::Write;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    file.write_all(content.as_bytes())?;
    Ok(())
}

pub fn list_notes(notes_dir: &Path, category: &str) -> Result<Vec<PathBuf>> {
    let dir = notes_dir.join(category);
    if !dir.exists() {
        return Ok(vec![]);
    }
    let mut entries: Vec<PathBuf> = std::fs::read_dir(&dir)?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().map_or(false, |ext| ext == "md"))
        .collect();
    entries.sort_by(|a, b| b.cmp(a)); // newest first
    Ok(entries)
}

pub fn count_words_in_text(text: &str) -> usize {
    text.split_whitespace().count()
}

/// Parses "**Mood before:** 7" or "**Mood after:** 7" lines.
/// Returns Some(score) only for numeric values 1–10.
pub fn parse_mood_score(line: &str) -> Option<u8> {
    let value = line
        .trim()
        .strip_prefix("**Mood before:**")
        .or_else(|| line.trim().strip_prefix("**Mood after:**"))?
        .trim();
    value.parse::<u8>().ok().filter(|&n| (1..=10).contains(&n))
}

/// Returns the cleaned lines of the most recent monitoring entry across all files.
/// Entry headers (`## HH:MM`) are stripped to just the time; `**...**` markers removed.
pub fn last_monitoring_entry(notes_dir: &Path) -> Option<Vec<String>> {
    let files = list_notes(notes_dir, "monitoring").ok()?;
    for path in files {
        let content = std::fs::read_to_string(&path).ok()?;
        let lines: Vec<&str> = content.lines().collect();

        // Find the last line that looks like an entry header: ## HH:MM
        let start = lines.iter().rposition(|l| {
            l.strip_prefix("## ")
                .map_or(false, |rest| rest.len() == 5 && rest.as_bytes().get(2) == Some(&b':'))
        })?;

        // Collect until the --- separator, cleaning markdown as we go
        let mut entry: Vec<String> = lines[start..]
            .iter()
            .take_while(|l| !l.trim().starts_with("---"))
            .map(|l| {
                if let Some(rest) = l.strip_prefix("## ") {
                    rest.to_string()
                } else {
                    l.replace("**", "")
                }
            })
            .collect();

        // Drop trailing blank lines
        while entry.last().map_or(false, |l: &String| l.trim().is_empty()) {
            entry.pop();
        }

        if !entry.is_empty() {
            return Some(entry);
        }
    }
    None
}

/// Reads the `**Summary:**` field from a dream note, for display in the browser.
pub fn read_dream_summary(path: &Path) -> Option<String> {
    let content = std::fs::read_to_string(path).ok()?;
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("**Summary:**") {
            let s = rest.trim().to_string();
            if !s.is_empty() && s != "N/A" {
                return Some(s);
            }
        }
    }
    None
}

fn last_note_file() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join("jernul/last")
}

pub fn save_last_note(path: &Path) -> Result<()> {
    let last = last_note_file();
    if let Some(parent) = last.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&last, path.to_string_lossy().as_bytes())?;
    Ok(())
}

pub fn load_last_note() -> Option<PathBuf> {
    let content = std::fs::read_to_string(last_note_file()).ok()?;
    let path = PathBuf::from(content.trim());
    if path.exists() { Some(path) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn tmp() -> TempDir {
        tempfile::tempdir().unwrap()
    }

    #[test]
    fn today_monitoring_path_is_under_monitoring_dir() {
        let dir = tmp();
        let path = today_monitoring_path(dir.path());
        assert!(path.starts_with(dir.path().join("monitoring")));
        assert_eq!(path.extension().unwrap(), "md");
    }

    #[test]
    fn journal_date_rolls_back_before_cutoff() {
        use chrono::{NaiveDate, NaiveTime, TimeZone};
        // 2am on Jan 2 → should resolve to Jan 1
        let dt = chrono::Local
            .from_local_datetime(
                &NaiveDate::from_ymd_opt(2026, 1, 2)
                    .unwrap()
                    .and_time(NaiveTime::from_hms_opt(2, 0, 0).unwrap()),
            )
            .unwrap();
        let date = if dt.hour() < LATE_NIGHT_CUTOFF {
            (dt - Duration::days(1)).date_naive()
        } else {
            dt.date_naive()
        };
        assert_eq!(date, NaiveDate::from_ymd_opt(2026, 1, 1).unwrap());
    }

    #[test]
    fn journal_date_stays_same_at_cutoff() {
        use chrono::{NaiveDate, NaiveTime, TimeZone};
        // Exactly 4am on Jan 2 → should resolve to Jan 2
        let dt = chrono::Local
            .from_local_datetime(
                &NaiveDate::from_ymd_opt(2026, 1, 2)
                    .unwrap()
                    .and_time(NaiveTime::from_hms_opt(4, 0, 0).unwrap()),
            )
            .unwrap();
        let date = if dt.hour() < LATE_NIGHT_CUTOFF {
            (dt - Duration::days(1)).date_naive()
        } else {
            dt.date_naive()
        };
        assert_eq!(date, NaiveDate::from_ymd_opt(2026, 1, 2).unwrap());
    }

    #[test]
    fn fallback_name_has_datetime_format() {
        let name = fallback_name();
        assert_eq!(name.len(), 16); // YYYY-MM-DD-HH-MM
        assert!(name.chars().nth(4) == Some('-'));
    }

    #[test]
    fn write_and_list_notes() {
        let dir = tmp();
        let path = note_path(dir.path(), "freeform", "test-note");
        write_file(&path, "hello world").unwrap();
        let notes = list_notes(dir.path(), "freeform").unwrap();
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0], path);
    }

    #[test]
    fn list_notes_returns_empty_for_missing_category() {
        let dir = tmp();
        let notes = list_notes(dir.path(), "nonexistent").unwrap();
        assert!(notes.is_empty());
    }

    #[test]
    fn append_adds_content_to_existing_file() {
        let dir = tmp();
        let path = dir.path().join("test.md");
        write_file(&path, "first\n").unwrap();
        append_to_file(&path, "second\n").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "first\nsecond\n");
    }

    #[test]
    fn append_creates_file_if_missing() {
        let dir = tmp();
        let path = dir.path().join("new.md");
        append_to_file(&path, "hello\n").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "hello\n");
    }

    #[test]
    fn count_words_in_text_splits_on_whitespace() {
        assert_eq!(count_words_in_text("hello world"), 2);
        assert_eq!(count_words_in_text("  one  two  three  "), 3);
        assert_eq!(count_words_in_text(""), 0);
    }

    #[test]
    fn parse_mood_score_accepts_valid_range() {
        assert_eq!(parse_mood_score("**Mood before:** 1"), Some(1));
        assert_eq!(parse_mood_score("**Mood before:** 7"), Some(7));
        assert_eq!(parse_mood_score("**Mood after:** 10"), Some(10));
    }

    #[test]
    fn parse_mood_score_rejects_out_of_range() {
        assert_eq!(parse_mood_score("**Mood before:** 0"), None);
        assert_eq!(parse_mood_score("**Mood before:** 11"), None);
    }

    #[test]
    fn parse_mood_score_rejects_text_mood() {
        assert_eq!(parse_mood_score("**Mood before:** feeling great"), None);
        assert_eq!(parse_mood_score("**Mood before:** N/A"), None);
    }
}
