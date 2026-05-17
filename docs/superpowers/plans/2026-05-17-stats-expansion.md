# Stats Expansion + Note Counts Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add rich stats sub-screens (mood, dreams, writing habits, word frequency), a stats splash screen with sub-menu navigation, and per-category note counts in the main menu and category pickers.

**Architecture:** Expand `src/stats.rs` with a new `RichStats` type and `compute_rich()` function that parses mood entries, dream metadata, word frequency, and writing streaks. Refactor `StatsScreen` into a splash/navigator that pushes four new sub-screens. Add lightweight `count_by_category()` for note counts in pickers; use the existing `compute()` for the main menu totals.

**Tech Stack:** Rust 2024, Ratatui 0.29, Crossterm 0.28, Chrono. All screens implement `Screen` trait with `render(&mut Frame)` + `handle_input(KeyEvent) -> Action`.

---

## File Map

| Action | File | Purpose |
|--------|------|---------|
| Modify | `src/stats.rs` | Add `CATEGORY_NAMES`, `MoodEntry`, `RichStats`, `count_by_category`, `compute_rich`, `format_number` |
| Modify | `src/screens/main_menu.rs` | Show total note count + word count below title |
| Modify | `src/screens/category_picker.rs` | Show per-category count to right of each item; use `CATEGORY_NAMES` from stats |
| Modify | `src/screens/note_browser.rs` | Show per-category count at category-select level; use `CATEGORY_NAMES` from stats |
| Create | `src/screens/mood_stats.rs` | Mood sub-screen: sparklines, distribution, 7d/60d/all-time toggle |
| Create | `src/screens/dream_stats.rs` | Dream sub-screen: topics bar chart, mood distribution, top people |
| Create | `src/screens/writing_habits.rs` | Habits sub-screen: streak, calendar heatmap, active hours |
| Create | `src/screens/word_freq.rs` | Word frequency sub-screen: top 20 words with bars |
| Modify | `src/screens/stats.rs` | Refactor into splash with stats overview + navigable sub-menu |
| Modify | `src/screens/mod.rs` | Register four new screen modules |

---

## Task 1: Enhanced stats data layer

**Files:**
- Modify: `src/stats.rs`

- [ ] **Step 1: Write failing tests**

Add to the `#[cfg(test)]` block in `src/stats.rs`:

```rust
    #[test]
    fn count_by_category_counts_md_files() {
        let dir = tmp();
        write(&dir, "monitoring", "2026-05-01", "content");
        write(&dir, "monitoring", "2026-05-02", "content");
        write(&dir, "dreams", "2026-05-01", "content");
        let counts = count_by_category(dir.path());
        assert_eq!(counts[0], 2); // monitoring
        assert_eq!(counts[1], 0); // lists
        assert_eq!(counts[2], 1); // dreams
        assert_eq!(counts[3], 0); // freeform
    }

    #[test]
    fn compute_rich_parses_mood_entries() {
        let dir = tmp();
        write(&dir, "monitoring", "2026-05-01",
            "## 09:00\n**Mood before:** 6\n**Mood after:** 7\n\n---\n\n");
        let rich = compute_rich(dir.path());
        assert_eq!(rich.mood_entries.len(), 1);
        assert_eq!(rich.mood_entries[0].before, Some(6));
        assert_eq!(rich.mood_entries[0].after, Some(7));
    }

    #[test]
    fn compute_rich_parses_dream_topics_and_people() {
        let dir = tmp();
        write(&dir, "dreams", "2026-05-01",
            "**Topics:** fun, scary\n**Mood on waking:** 7\n**People:** Alice, Bob\n");
        let rich = compute_rich(dir.path());
        assert_eq!(rich.dream_topics.get("fun"), Some(&1));
        assert_eq!(rich.dream_topics.get("scary"), Some(&1));
        assert_eq!(rich.dream_moods, vec![7]);
        // dream_people sorted by count desc; both are 1 so either order is fine
        let names: Vec<&str> = rich.dream_people.iter().map(|(n, _)| n.as_str()).collect();
        assert!(names.contains(&"Alice"));
        assert!(names.contains(&"Bob"));
    }

    #[test]
    fn longest_streak_finds_consecutive_days() {
        let mut dates = BTreeSet::new();
        dates.insert(NaiveDate::from_ymd_opt(2026, 5, 10).unwrap());
        dates.insert(NaiveDate::from_ymd_opt(2026, 5, 11).unwrap());
        dates.insert(NaiveDate::from_ymd_opt(2026, 5, 12).unwrap());
        dates.insert(NaiveDate::from_ymd_opt(2026, 5, 14).unwrap()); // gap
        let stats = RichStats {
            total_words: 0, category_counts: [0; 4], category_words: [0; 4],
            mood_entries: vec![], top_words: vec![], dream_topics: HashMap::new(),
            dream_moods: vec![], dream_people: vec![], entry_hours: vec![],
            entry_dates: dates,
        };
        assert_eq!(stats.longest_streak(), 3);
    }

    #[test]
    fn word_freq_excludes_stop_words_and_short_words() {
        let dir = tmp();
        write(&dir, "freeform", "note", "the cat sat on the mat");
        let rich = compute_rich(dir.path());
        let words: Vec<&str> = rich.top_words.iter().map(|(w, _)| w.as_str()).collect();
        assert!(words.contains(&"cat"));
        assert!(words.contains(&"sat"));
        assert!(words.contains(&"mat"));
        assert!(!words.contains(&"the"));
        assert!(!words.contains(&"on"));
    }

    #[test]
    fn format_number_adds_commas() {
        assert_eq!(format_number(1000), "1,000");
        assert_eq!(format_number(12345), "12,345");
        assert_eq!(format_number(999), "999");
    }
```

- [ ] **Step 2: Run tests — expect compile failure**

```bash
cargo test 2>&1 | head -30
```

Expected: compile error — `count_by_category`, `compute_rich`, `RichStats`, `BTreeSet`, `HashMap`, `NaiveDate` not defined.

- [ ] **Step 3: Implement the data layer**

Replace the entire content of `src/stats.rs` with the following (preserving all existing tests at the bottom):

```rust
use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use chrono::{Duration, Local, NaiveDate};
use crate::notes::{count_words_in_text, list_notes};

pub const CATEGORY_NAMES: [&str; 4] = ["monitoring", "lists", "dreams", "freeform"];

// ── Legacy type (kept for main_menu usage) ────────────────────────────────────

#[derive(Debug, Default)]
pub struct NoteStats {
    pub total_entries: usize,
    pub total_words: usize,
    pub mood_scores: Vec<u8>,
}

impl NoteStats {
    pub fn avg_words_per_entry(&self) -> usize {
        if self.total_entries == 0 { 0 } else { self.total_words / self.total_entries }
    }
    pub fn avg_mood(&self) -> Option<f32> {
        if self.mood_scores.is_empty() { return None; }
        let sum: u32 = self.mood_scores.iter().map(|&s| s as u32).sum();
        Some(sum as f32 / self.mood_scores.len() as f32)
    }
}

pub fn compute(notes_dir: &Path) -> NoteStats {
    let mut stats = NoteStats::default();
    for cat in CATEGORY_NAMES {
        let dir = notes_dir.join(cat);
        if !dir.exists() { continue; }
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.filter_map(|e| e.ok()) {
            let path = entry.path();
            if path.extension().map_or(true, |e| e != "md") { continue; }
            let Ok(content) = std::fs::read_to_string(&path) else { continue };
            stats.total_entries += 1;
            stats.total_words += count_words_in_text(&content);
            for line in content.lines() {
                if let Some(score) = crate::notes::parse_mood_score(line) {
                    stats.mood_scores.push(score);
                }
            }
        }
    }
    stats
}

// ── Rich stats ─────────────────────────────────────────────────────────────────

pub struct MoodEntry {
    pub date: NaiveDate,
    pub before: Option<u8>,
    pub after: Option<u8>,
}

pub struct RichStats {
    pub total_words: usize,
    pub category_counts: [usize; 4],  // indexed by CATEGORY_NAMES
    pub category_words: [usize; 4],
    pub mood_entries: Vec<MoodEntry>,          // sorted by date asc
    pub top_words: Vec<(String, usize)>,       // sorted by count desc, stop-filtered
    pub dream_topics: HashMap<String, usize>,
    pub dream_moods: Vec<u8>,                  // "Mood on waking" scores
    pub dream_people: Vec<(String, usize)>,    // sorted by count desc
    pub entry_hours: Vec<u32>,                 // hour of each monitoring entry header
    pub entry_dates: BTreeSet<NaiveDate>,      // dates with monitoring files
}

impl RichStats {
    pub fn total_entries(&self) -> usize {
        self.category_counts.iter().sum()
    }

    pub fn current_streak(&self) -> usize {
        let mut day = Local::now().date_naive();
        let mut count = 0;
        loop {
            if self.entry_dates.contains(&day) {
                count += 1;
                match day.pred_opt() {
                    Some(prev) => day = prev,
                    None => break,
                }
            } else {
                break;
            }
        }
        count
    }

    pub fn longest_streak(&self) -> usize {
        let dates: Vec<NaiveDate> = self.entry_dates.iter().copied().collect();
        if dates.is_empty() { return 0; }
        let mut max_run = 1usize;
        let mut run = 1usize;
        for w in dates.windows(2) {
            if w[1] == w[0] + Duration::days(1) {
                run += 1;
                if run > max_run { max_run = run; }
            } else {
                run = 1;
            }
        }
        max_run
    }
}

const STOP_WORDS: &[&str] = &[
    "a", "an", "the", "and", "or", "but", "in", "on", "at", "to", "for",
    "of", "with", "by", "from", "is", "was", "are", "were", "be", "been",
    "being", "have", "has", "had", "do", "does", "did", "not", "i", "you",
    "he", "she", "it", "we", "they", "me", "him", "her", "us", "them",
    "my", "your", "his", "its", "our", "their", "this", "that", "these",
    "those", "what", "which", "who", "when", "where", "why", "how", "all",
    "would", "could", "should", "will", "can", "may", "might", "shall",
    "must", "also", "just", "so", "if", "as", "than", "then", "up", "out",
    "no", "about", "more", "some", "any", "there", "here", "one", "two",
    "said", "back", "after", "before", "now", "only", "very", "really",
    "much", "going", "im", "ive", "id", "ill", "dont", "didnt", "doesnt",
    "wasnt", "werent", "havent", "wouldnt", "couldnt", "shouldnt", "wont",
    "cant", "isnt", "arent",
];

pub fn count_by_category(notes_dir: &Path) -> [usize; 4] {
    CATEGORY_NAMES.map(|cat| {
        let dir = notes_dir.join(cat);
        if !dir.exists() { return 0; }
        std::fs::read_dir(&dir)
            .map(|it| {
                it.filter_map(|e| e.ok())
                    .filter(|e| e.path().extension().map_or(false, |x| x == "md"))
                    .count()
            })
            .unwrap_or(0)
    })
}

pub fn compute_rich(notes_dir: &Path) -> RichStats {
    let stop_set: std::collections::HashSet<&str> = STOP_WORDS.iter().copied().collect();
    let mut word_freq: HashMap<String, usize> = HashMap::new();
    let mut people_freq: HashMap<String, usize> = HashMap::new();

    let mut stats = RichStats {
        total_words: 0,
        category_counts: [0; 4],
        category_words: [0; 4],
        mood_entries: Vec::new(),
        top_words: Vec::new(),
        dream_topics: HashMap::new(),
        dream_moods: Vec::new(),
        dream_people: Vec::new(),
        entry_hours: Vec::new(),
        entry_dates: BTreeSet::new(),
    };

    for (i, &cat) in CATEGORY_NAMES.iter().enumerate() {
        let files = match list_notes(notes_dir, cat) {
            Ok(f) => f,
            Err(_) => continue,
        };
        stats.category_counts[i] = files.len();

        for path in &files {
            let Ok(content) = std::fs::read_to_string(path) else { continue };
            let words = count_words_in_text(&content);
            stats.total_words += words;
            stats.category_words[i] += words;

            for raw in content.split_whitespace() {
                let clean: String = raw.chars()
                    .filter(|c| c.is_alphabetic())
                    .map(|c| c.to_lowercase().next().unwrap())
                    .collect();
                if clean.len() >= 3 && !stop_set.contains(clean.as_str()) {
                    *word_freq.entry(clean).or_insert(0) += 1;
                }
            }

            match cat {
                "monitoring" => {
                    if let Some(date) = path.file_stem()
                        .and_then(|s| s.to_str())
                        .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
                    {
                        stats.entry_dates.insert(date);
                        parse_monitoring_content(
                            date, &content,
                            &mut stats.mood_entries,
                            &mut stats.entry_hours,
                        );
                    }
                }
                "dreams" => {
                    parse_dream_content(
                        &content,
                        &mut stats.dream_topics,
                        &mut stats.dream_moods,
                        &mut people_freq,
                    );
                }
                _ => {}
            }
        }
    }

    stats.mood_entries.sort_by_key(|e| e.date);

    let mut words: Vec<(String, usize)> = word_freq.into_iter().collect();
    words.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    stats.top_words = words;

    let mut people: Vec<(String, usize)> = people_freq.into_iter().collect();
    people.sort_by(|a, b| b.1.cmp(&a.1));
    stats.dream_people = people;

    stats
}

fn parse_monitoring_content(
    date: NaiveDate,
    content: &str,
    entries: &mut Vec<MoodEntry>,
    hours: &mut Vec<u32>,
) {
    let mut cur_before: Option<u8> = None;
    let mut cur_after: Option<u8> = None;
    let mut in_entry = false;

    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("## ") {
            if in_entry && (cur_before.is_some() || cur_after.is_some()) {
                entries.push(MoodEntry { date, before: cur_before, after: cur_after });
            }
            cur_before = None;
            cur_after = None;
            in_entry = true;
            if rest.len() >= 5 && rest.as_bytes().get(2) == Some(&b':') {
                if let Ok(h) = rest[..2].parse::<u32>() {
                    hours.push(h);
                }
            }
        } else if line.trim() == "---" {
            if in_entry && (cur_before.is_some() || cur_after.is_some()) {
                entries.push(MoodEntry { date, before: cur_before, after: cur_after });
            }
            cur_before = None;
            cur_after = None;
            in_entry = false;
        } else if let Some(rest) = line.trim().strip_prefix("**Mood before:**") {
            cur_before = rest.trim().parse::<u8>().ok().filter(|&n| (1..=10).contains(&n));
        } else if let Some(rest) = line.trim().strip_prefix("**Mood after:**") {
            cur_after = rest.trim().parse::<u8>().ok().filter(|&n| (1..=10).contains(&n));
        }
    }
    if in_entry && (cur_before.is_some() || cur_after.is_some()) {
        entries.push(MoodEntry { date, before: cur_before, after: cur_after });
    }
}

fn parse_dream_content(
    content: &str,
    topics: &mut HashMap<String, usize>,
    moods: &mut Vec<u8>,
    people: &mut HashMap<String, usize>,
) {
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("**Topics:**") {
            for topic in rest.split(',') {
                let t = topic.trim().to_lowercase();
                if !t.is_empty() && t != "none" {
                    *topics.entry(t).or_insert(0) += 1;
                }
            }
        } else if let Some(rest) = line.strip_prefix("**Mood on waking:**") {
            if let Ok(n) = rest.trim().parse::<u8>() {
                if (1..=10).contains(&n) { moods.push(n); }
            }
        } else if let Some(rest) = line.strip_prefix("**People:**") {
            for person in rest.split(',') {
                let p = person.trim().to_string();
                if !p.is_empty() && p != "N/A" {
                    *people.entry(p).or_insert(0) += 1;
                }
            }
        }
    }
}

pub fn format_number(n: usize) -> String {
    let s = n.to_string();
    let mut result = String::new();
    for (i, c) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 { result.push(','); }
        result.push(c);
    }
    result.chars().rev().collect()
}

// ── Tests ──────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeSet, HashMap};
    use chrono::NaiveDate;
    use std::fs;
    use tempfile::TempDir;

    fn tmp() -> TempDir { tempfile::tempdir().unwrap() }

    fn write(dir: &TempDir, category: &str, name: &str, content: &str) {
        let cat_dir = dir.path().join(category);
        fs::create_dir_all(&cat_dir).unwrap();
        fs::write(cat_dir.join(format!("{}.md", name)), content).unwrap();
    }

    // ── legacy tests (unchanged) ───────────────────────────────────────────────

    #[test]
    fn counts_entries_and_words() {
        let dir = tmp();
        write(&dir, "freeform", "note1", "hello world");
        write(&dir, "freeform", "note2", "one two three four");
        let stats = compute(dir.path());
        assert_eq!(stats.total_entries, 2);
        assert_eq!(stats.total_words, 6);
    }

    #[test]
    fn extracts_mood_scores_from_monitoring_file() {
        let dir = tmp();
        write(&dir, "monitoring", "2026-05-16", "**Mood before:** 7\n**Mood after:** 8\n");
        let stats = compute(dir.path());
        assert_eq!(stats.mood_scores, vec![7, 8]);
    }

    #[test]
    fn ignores_text_moods_in_scores() {
        let dir = tmp();
        write(&dir, "monitoring", "2026-05-16", "**Mood before:** feeling anxious\n**Mood after:** 6\n");
        let stats = compute(dir.path());
        assert_eq!(stats.mood_scores, vec![6]);
    }

    #[test]
    fn avg_mood_is_none_with_no_scores() {
        let stats = NoteStats::default();
        assert!(stats.avg_mood().is_none());
    }

    #[test]
    fn avg_mood_averages_scores() {
        let stats = NoteStats { mood_scores: vec![6, 8, 10], ..Default::default() };
        let avg = stats.avg_mood().unwrap();
        assert!((avg - 8.0).abs() < 0.01);
    }

    // ── new tests ──────────────────────────────────────────────────────────────

    #[test]
    fn count_by_category_counts_md_files() {
        let dir = tmp();
        write(&dir, "monitoring", "2026-05-01", "content");
        write(&dir, "monitoring", "2026-05-02", "content");
        write(&dir, "dreams", "2026-05-01", "content");
        let counts = count_by_category(dir.path());
        assert_eq!(counts[0], 2);
        assert_eq!(counts[1], 0);
        assert_eq!(counts[2], 1);
        assert_eq!(counts[3], 0);
    }

    #[test]
    fn compute_rich_parses_mood_entries() {
        let dir = tmp();
        write(&dir, "monitoring", "2026-05-01",
            "## 09:00\n**Mood before:** 6\n**Mood after:** 7\n\n---\n\n");
        let rich = compute_rich(dir.path());
        assert_eq!(rich.mood_entries.len(), 1);
        assert_eq!(rich.mood_entries[0].before, Some(6));
        assert_eq!(rich.mood_entries[0].after, Some(7));
    }

    #[test]
    fn compute_rich_parses_dream_topics_and_people() {
        let dir = tmp();
        write(&dir, "dreams", "2026-05-01",
            "**Topics:** fun, scary\n**Mood on waking:** 7\n**People:** Alice, Bob\n");
        let rich = compute_rich(dir.path());
        assert_eq!(rich.dream_topics.get("fun"), Some(&1));
        assert_eq!(rich.dream_topics.get("scary"), Some(&1));
        assert_eq!(rich.dream_moods, vec![7]);
        let names: Vec<&str> = rich.dream_people.iter().map(|(n, _)| n.as_str()).collect();
        assert!(names.contains(&"Alice"));
        assert!(names.contains(&"Bob"));
    }

    #[test]
    fn longest_streak_finds_consecutive_days() {
        let mut dates = BTreeSet::new();
        dates.insert(NaiveDate::from_ymd_opt(2026, 5, 10).unwrap());
        dates.insert(NaiveDate::from_ymd_opt(2026, 5, 11).unwrap());
        dates.insert(NaiveDate::from_ymd_opt(2026, 5, 12).unwrap());
        dates.insert(NaiveDate::from_ymd_opt(2026, 5, 14).unwrap());
        let stats = RichStats {
            total_words: 0, category_counts: [0; 4], category_words: [0; 4],
            mood_entries: vec![], top_words: vec![], dream_topics: HashMap::new(),
            dream_moods: vec![], dream_people: vec![], entry_hours: vec![],
            entry_dates: dates,
        };
        assert_eq!(stats.longest_streak(), 3);
    }

    #[test]
    fn word_freq_excludes_stop_words_and_short_words() {
        let dir = tmp();
        write(&dir, "freeform", "note", "the cat sat on the mat");
        let rich = compute_rich(dir.path());
        let words: Vec<&str> = rich.top_words.iter().map(|(w, _)| w.as_str()).collect();
        assert!(words.contains(&"cat"));
        assert!(words.contains(&"sat"));
        assert!(words.contains(&"mat"));
        assert!(!words.contains(&"the"));
        assert!(!words.contains(&"on"));
    }

    #[test]
    fn format_number_adds_commas() {
        assert_eq!(format_number(1000), "1,000");
        assert_eq!(format_number(12345), "12,345");
        assert_eq!(format_number(999), "999");
    }
}
```

- [ ] **Step 4: Run tests — all must pass**

```bash
cargo test 2>&1
```

Expected: all tests pass, no warnings. The `longest_streak` test may fail if `current_streak` looks at today's date — that's fine, only `longest_streak` is tested in isolation.

- [ ] **Step 5: Update category_picker.rs to use CATEGORY_NAMES from stats**

In `src/screens/category_picker.rs`, replace the top-level constant and its usages:

```rust
// Remove this line:
pub const CATEGORIES: &[&str] = &["monitoring", "lists", "dreams", "freeform"];

// Add to imports:
use crate::{config::Config, screen::{Action, Screen}, stats::{self, CATEGORY_NAMES}, theme};
```

In `render()`, replace:
```rust
// Old:
let chunks = Layout::default()
    .direction(Direction::Vertical)
    .constraints([
        Constraint::Fill(1),
        Constraint::Length(CATEGORIES.len() as u16 + 4),
        Constraint::Fill(1),
    ])
    .split(area);

let mut lines: Vec<Line> = vec![
    Line::from(vec![Span::styled("NEW NOTE · SELECT CATEGORY", theme::selected())]),
    Line::from(""),
];

for (i, cat) in CATEGORIES.iter().enumerate() {
    let is_sel = i == self.selected;
    let style = if is_sel { theme::selected() } else { theme::normal() };
    let arrow = if is_sel { "→  " } else { "   " };
    lines.push(Line::from(vec![
        Span::styled(arrow, style),
        Span::styled(*cat, style),
    ]));
}
```

```rust
// New:
let counts = stats::count_by_category(&self.config.notes_dir);

let chunks = Layout::default()
    .direction(Direction::Vertical)
    .constraints([
        Constraint::Fill(1),
        Constraint::Length(CATEGORY_NAMES.len() as u16 + 4),
        Constraint::Fill(1),
    ])
    .split(area);

let mut lines: Vec<Line> = vec![
    Line::from(vec![Span::styled("NEW NOTE · SELECT CATEGORY", theme::selected())]),
    Line::from(""),
];

for (i, cat) in CATEGORY_NAMES.iter().enumerate() {
    let is_sel = i == self.selected;
    let style = if is_sel { theme::selected() } else { theme::normal() };
    let arrow = if is_sel { "→  " } else { "   " };
    let pad = " ".repeat(16_usize.saturating_sub(cat.len()));
    lines.push(Line::from(vec![
        Span::styled(arrow, style),
        Span::styled(*cat, style),
        Span::styled(format!("{}{}", pad, counts[i]), theme::dimmed()),
    ]));
}
```

In `handle_input()`, replace `CATEGORIES` with `CATEGORY_NAMES`:

```rust
// Old:
KeyCode::Char('j') | KeyCode::Down => {
    self.selected = (self.selected + 1) % CATEGORIES.len();
    ...
}
...
KeyCode::Enter => {
    crate::categories::build_action(CATEGORIES[self.selected], &self.config)
}
```

```rust
// New:
KeyCode::Char('j') | KeyCode::Down => {
    self.selected = (self.selected + 1) % CATEGORY_NAMES.len();
    ...
}
...
KeyCode::Enter => {
    crate::categories::build_action(CATEGORY_NAMES[self.selected], &self.config)
}
```

- [ ] **Step 6: Update note_browser.rs to use CATEGORY_NAMES from stats**

In `src/screens/note_browser.rs`, change the import:

```rust
// Old:
use crate::{config::Config, notes, screen::{Action, AfterNvim, Screen}, screens::category_picker::CATEGORIES, theme};

// New:
use crate::{config::Config, notes, screen::{Action, AfterNvim, Screen}, stats::{self, CATEGORY_NAMES}, theme};
```

In `render()` at the `Level::Categories` arm, add counts and replace `CATEGORIES` with `CATEGORY_NAMES`:

```rust
// In the Level::Categories render arm, replace:
for (i, cat) in CATEGORIES.iter().enumerate() {
    let is_sel = i == self.selected;
    let style = if is_sel { theme::selected() } else { theme::normal() };
    let arrow = if is_sel { "→  " } else { "   " };
    ls.push(Line::from(vec![
        Span::styled(arrow, style),
        Span::styled(*cat, style),
    ]));
}

// With:
let counts = stats::count_by_category(&self.config.notes_dir);
for (i, cat) in CATEGORY_NAMES.iter().enumerate() {
    let is_sel = i == self.selected;
    let style = if is_sel { theme::selected() } else { theme::normal() };
    let arrow = if is_sel { "→  " } else { "   " };
    let pad = " ".repeat(16_usize.saturating_sub(cat.len()));
    ls.push(Line::from(vec![
        Span::styled(arrow, style),
        Span::styled(*cat, style),
        Span::styled(format!("{}{}", pad, counts[i]), theme::dimmed()),
    ]));
}
```

In `handle_input()`, replace all `CATEGORIES` with `CATEGORY_NAMES`:

```rust
// Level::Categories arm:
KeyCode::Char('j') | KeyCode::Down => {
    self.selected = (self.selected + 1) % CATEGORY_NAMES.len();
    Action::None
}
...
KeyCode::Enter => {
    let category = CATEGORY_NAMES[self.selected].to_string();
    ...
}
```

- [ ] **Step 7: Build and verify**

```bash
cargo build 2>&1
```

Expected: clean build, no errors, possibly a warning that `CATEGORIES` export is gone (if anything still imports it — fix any such import).

- [ ] **Step 8: Commit**

```bash
git add src/stats.rs src/screens/category_picker.rs src/screens/note_browser.rs
git commit -m "feat: expand stats data layer with RichStats, count_by_category, and category note counts"
```

---

## Task 2: Note counts in main menu

**Files:**
- Modify: `src/screens/main_menu.rs`

- [ ] **Step 1: Add stats import and update render**

In `src/screens/main_menu.rs`, add `stats` to the import:

```rust
use crate::{config::Config, notes, screen::{Action, Screen}, stats, theme};
```

In `render()`, after computing `last_entry` and `preview_rows`, add a call to `stats::compute`:

```rust
let note_stats = stats::compute(&self.config.notes_dir);
```

Change `row_count` and `menu_height`:

```rust
// Old:
let row_count = ITEMS.len() as u16 + 3; // items + quit + blank + hint
let chunks = Layout::default()
    .direction(Direction::Vertical)
    .constraints([
        Constraint::Fill(1),
        Constraint::Length(row_count + 2),
        Constraint::Length(preview_rows),
        Constraint::Fill(1),
    ])
    .split(area);

// New:
let row_count = ITEMS.len() as u16 + 3; // items + quit + blank + hint
let menu_height = row_count + 3;         // title + stats line + blank
let chunks = Layout::default()
    .direction(Direction::Vertical)
    .constraints([
        Constraint::Fill(1),
        Constraint::Length(menu_height),
        Constraint::Length(preview_rows),
        Constraint::Fill(1),
    ])
    .split(area);
```

In the `lines` construction, insert the stats line after the title:

```rust
// Old:
let mut lines: Vec<Line> = vec![
    Line::from(vec![Span::styled("J E R N U L", theme::selected())]),
    Line::from(""),
];

// New:
let mut lines: Vec<Line> = vec![
    Line::from(vec![Span::styled("J E R N U L", theme::selected())]),
    Line::from(vec![Span::styled(
        format!("{} notes · {} words",
            note_stats.total_entries,
            stats::format_number(note_stats.total_words),
        ),
        theme::dimmed(),
    )]),
    Line::from(""),
];
```

- [ ] **Step 2: Build and verify**

```bash
cargo build 2>&1
```

Expected: clean build.

- [ ] **Step 3: Commit**

```bash
git add src/screens/main_menu.rs
git commit -m "feat: show total note count and word count on main menu"
```

---

## Task 3: Mood Stats sub-screen

**Files:**
- Create: `src/screens/mood_stats.rs`
- Modify: `src/screens/mod.rs`

- [ ] **Step 1: Create mood_stats.rs**

Create `src/screens/mood_stats.rs` with the following content:

```rust
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Margin},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use chrono::{Duration, Local};
use crate::{config::Config, screen::{Action, Screen}, stats, theme};

#[derive(Clone, Copy)]
enum DateRange { Days7, Days60, AllTime }

impl DateRange {
    fn label(self) -> &'static str {
        match self {
            DateRange::Days7 => "last 7 days",
            DateRange::Days60 => "last 60 days",
            DateRange::AllTime => "all time",
        }
    }
    fn next(self) -> Self {
        match self {
            DateRange::Days7 => DateRange::Days60,
            DateRange::Days60 => DateRange::AllTime,
            DateRange::AllTime => DateRange::Days7,
        }
    }
}

pub struct MoodStatsScreen {
    config: Config,
    range: DateRange,
}

impl MoodStatsScreen {
    pub fn new(config: Config) -> Self {
        Self { config, range: DateRange::Days7 }
    }
}

fn sparkline(scores: &[u64]) -> String {
    let blocks = ["▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"];
    scores.iter()
        .map(|&s| blocks[((s as usize).saturating_sub(1)).min(7)])
        .collect::<Vec<_>>()
        .join("")
}

impl Screen for MoodStatsScreen {
    fn render(&mut self, frame: &mut Frame) {
        let area = frame.area();
        frame.render_widget(Block::default().style(theme::base_block()), area);

        let data = stats::compute_rich(&self.config.notes_dir);

        let filtered: Vec<&stats::MoodEntry> = match self.range {
            DateRange::Days7 => {
                let cutoff = Local::now().date_naive() - Duration::days(7);
                data.mood_entries.iter().filter(|e| e.date >= cutoff).collect()
            }
            DateRange::Days60 => {
                let cutoff = Local::now().date_naive() - Duration::days(60);
                data.mood_entries.iter().filter(|e| e.date >= cutoff).collect()
            }
            DateRange::AllTime => data.mood_entries.iter().collect(),
        };

        let before_scores: Vec<u64> = filtered.iter().filter_map(|e| e.before).map(|b| b as u64).collect();
        let after_scores: Vec<u64> = filtered.iter().filter_map(|e| e.after).map(|a| a as u64).collect();

        let avg = |v: &[u64]| if v.is_empty() { None } else {
            Some(v.iter().sum::<u64>() as f32 / v.len() as f32)
        };
        let avg_before = avg(&before_scores);
        let avg_after = avg(&after_scores);
        let avg_delta = match (avg_before, avg_after) {
            (Some(b), Some(a)) => Some(a - b),
            _ => None,
        };

        let mut before_dist = [0usize; 10];
        for &s in &before_scores {
            if s >= 1 && s <= 10 { before_dist[(s - 1) as usize] += 1; }
        }
        let dist_max = *before_dist.iter().max().unwrap_or(&1).max(&1);

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(22),
                Constraint::Fill(1),
            ])
            .split(area);

        let mut lines: Vec<Line> = vec![
            Line::from(vec![Span::styled(
                format!("MOOD STATS · {}", self.range.label()),
                theme::selected(),
            )]),
            Line::from(""),
        ];

        if before_scores.is_empty() && after_scores.is_empty() {
            lines.push(Line::from(vec![Span::styled("  no mood data in range", theme::dimmed())]));
        } else {
            let fmt = |v: Option<f32>| v.map_or("N/A".to_string(), |x| format!("{:.1}", x));
            lines.push(Line::from(vec![
                Span::styled("before  ", theme::dimmed()),
                Span::styled(sparkline(&before_scores), Style::default().fg(theme::LAVENDER)),
                Span::styled(format!("  avg {}", fmt(avg_before)), theme::dimmed()),
            ]));
            lines.push(Line::from(vec![
                Span::styled("after   ", theme::dimmed()),
                Span::styled(sparkline(&after_scores), Style::default().fg(theme::GREEN)),
                Span::styled(format!("  avg {}", fmt(avg_after)), theme::dimmed()),
            ]));
            if let Some(delta) = avg_delta {
                let sign = if delta >= 0.0 { "+" } else { "" };
                let color = if delta >= 0.5 { theme::GREEN } else if delta <= -0.5 { theme::RED } else { theme::OVERLAY0 };
                lines.push(Line::from(vec![
                    Span::styled("delta   ", theme::dimmed()),
                    Span::styled(
                        format!("{}{:.1} avg change after journaling", sign, delta),
                        Style::default().fg(color),
                    ),
                ]));
            }
            lines.push(Line::from(""));
            lines.push(Line::from(vec![Span::styled("before distribution", theme::dimmed())]));
            for (i, &count) in before_dist.iter().enumerate() {
                let bar_len = if dist_max > 0 { count * 20 / dist_max } else { 0 };
                let bar = "█".repeat(bar_len);
                lines.push(Line::from(vec![
                    Span::styled(format!("{:2} ", i + 1), theme::dimmed()),
                    Span::styled(bar, Style::default().fg(theme::LAVENDER)),
                    Span::styled(format!(" {}", count), theme::normal()),
                ]));
            }
        }

        lines.push(Line::from(""));
        lines.push(Line::from(vec![
            Span::styled("t to cycle range · esc to go back", theme::dimmed()),
        ]));

        let inner = chunks[1].inner(Margin { horizontal: 4, vertical: 0 });
        frame.render_widget(
            Paragraph::new(lines)
                .block(Block::default()
                    .borders(Borders::BOTTOM)
                    .border_style(Style::default().fg(theme::SURFACE0)))
                .alignment(Alignment::Left),
            inner,
        );
    }

    fn handle_input(&mut self, key: KeyEvent) -> Action {
        match key.code {
            KeyCode::Char('t') => { self.range = self.range.next(); Action::None }
            KeyCode::Esc | KeyCode::Char('q') => Action::Pop,
            _ => Action::None,
        }
    }
}
```

- [ ] **Step 2: Register module**

In `src/screens/mod.rs`, add:

```rust
pub mod mood_stats;
```

- [ ] **Step 3: Build and verify**

```bash
cargo build 2>&1
```

Expected: clean build.

- [ ] **Step 4: Commit**

```bash
git add src/screens/mood_stats.rs src/screens/mod.rs
git commit -m "feat: add mood stats sub-screen with 7d/60d/all-time toggle and distribution chart"
```

---

## Task 4: Dream Stats sub-screen

**Files:**
- Create: `src/screens/dream_stats.rs`
- Modify: `src/screens/mod.rs`

- [ ] **Step 1: Create dream_stats.rs**

Create `src/screens/dream_stats.rs`:

```rust
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Margin},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use crate::{config::Config, screen::{Action, Screen}, stats, theme};

pub struct DreamStatsScreen {
    config: Config,
}

impl DreamStatsScreen {
    pub fn new(config: Config) -> Self {
        Self { config }
    }
}

impl Screen for DreamStatsScreen {
    fn render(&mut self, frame: &mut Frame) {
        let area = frame.area();
        frame.render_widget(Block::default().style(theme::base_block()), area);

        let data = stats::compute_rich(&self.config.notes_dir);

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(22),
                Constraint::Fill(1),
            ])
            .split(area);

        let mut lines: Vec<Line> = vec![
            Line::from(vec![Span::styled("DREAM STATS", theme::selected())]),
            Line::from(""),
        ];

        // dreams is index 2 in CATEGORY_NAMES
        if data.category_counts[2] == 0 {
            lines.push(Line::from(vec![Span::styled("  no dream notes yet", theme::dimmed())]));
        } else {
            // Topics bar chart
            lines.push(Line::from(vec![Span::styled("topics", theme::dimmed())]));
            let topic_order = ["fun", "scary", "horny", "paralysis", "weird"];
            let max_topic = topic_order.iter()
                .filter_map(|t| data.dream_topics.get(*t))
                .copied()
                .max()
                .unwrap_or(0)
                .max(1);
            for topic in &topic_order {
                let count = data.dream_topics.get(*topic).copied().unwrap_or(0);
                let bar_len = count * 20 / max_topic;
                let bar = "█".repeat(bar_len);
                lines.push(Line::from(vec![
                    Span::styled(format!("  {:10} ", topic), theme::dimmed()),
                    Span::styled(bar, Style::default().fg(theme::LAVENDER)),
                    Span::styled(format!(" {}", count), theme::normal()),
                ]));
            }
            lines.push(Line::from(""));

            // Mood on waking sparkline
            if !data.dream_moods.is_empty() {
                let blocks = ["▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"];
                let spark: String = data.dream_moods.iter()
                    .map(|&s| blocks[((s as usize).saturating_sub(1)).min(7)])
                    .collect::<Vec<_>>()
                    .join("");
                let avg = data.dream_moods.iter().map(|&s| s as f32).sum::<f32>()
                    / data.dream_moods.len() as f32;
                lines.push(Line::from(vec![
                    Span::styled("mood on waking  ", theme::dimmed()),
                    Span::styled(spark, Style::default().fg(theme::LAVENDER)),
                    Span::styled(format!("  avg {:.1}", avg), theme::dimmed()),
                ]));
                lines.push(Line::from(""));
            }

            // Top people
            if !data.dream_people.is_empty() {
                lines.push(Line::from(vec![Span::styled("top people", theme::dimmed())]));
                for (name, count) in data.dream_people.iter().take(5) {
                    lines.push(Line::from(vec![
                        Span::styled(format!("  {}", name), theme::normal()),
                        Span::styled(format!(" ({})", count), theme::dimmed()),
                    ]));
                }
            }
        }

        lines.push(Line::from(""));
        lines.push(Line::from(vec![Span::styled("esc to go back", theme::dimmed())]));

        let inner = chunks[1].inner(Margin { horizontal: 4, vertical: 0 });
        frame.render_widget(
            Paragraph::new(lines)
                .block(Block::default()
                    .borders(Borders::BOTTOM)
                    .border_style(Style::default().fg(theme::SURFACE0)))
                .alignment(Alignment::Left),
            inner,
        );
    }

    fn handle_input(&mut self, key: KeyEvent) -> Action {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => Action::Pop,
            _ => Action::None,
        }
    }
}
```

- [ ] **Step 2: Register module**

In `src/screens/mod.rs`, add:

```rust
pub mod dream_stats;
```

- [ ] **Step 3: Build and verify**

```bash
cargo build 2>&1
```

Expected: clean build.

- [ ] **Step 4: Commit**

```bash
git add src/screens/dream_stats.rs src/screens/mod.rs
git commit -m "feat: add dream stats sub-screen with topics, mood, and people"
```

---

## Task 5: Writing Habits sub-screen

**Files:**
- Create: `src/screens/writing_habits.rs`
- Modify: `src/screens/mod.rs`

- [ ] **Step 1: Create writing_habits.rs**

Create `src/screens/writing_habits.rs`:

```rust
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Margin},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use chrono::{Datelike, Duration, Local, NaiveDate, Weekday};
use crate::{config::Config, screen::{Action, Screen}, stats, theme};

pub struct WritingHabitsScreen {
    config: Config,
}

impl WritingHabitsScreen {
    pub fn new(config: Config) -> Self {
        Self { config }
    }
}

fn calendar_rows(entry_dates: &std::collections::BTreeSet<NaiveDate>) -> Vec<Vec<(NaiveDate, bool)>> {
    let today = Local::now().date_naive();
    let days_since_monday = today.weekday().num_days_from_monday() as i64;
    let this_monday = today - Duration::days(days_since_monday);
    let start = this_monday - Duration::days(28); // 5 weeks total

    (0..5)
        .map(|week| {
            (0..7)
                .map(|day| {
                    let d = start + Duration::days(week * 7 + day);
                    let has_entry = d <= today && entry_dates.contains(&d);
                    (d, has_entry)
                })
                .collect()
        })
        .collect()
}

impl Screen for WritingHabitsScreen {
    fn render(&mut self, frame: &mut Frame) {
        let area = frame.area();
        frame.render_widget(Block::default().style(theme::base_block()), area);

        let data = stats::compute_rich(&self.config.notes_dir);
        let today = Local::now().date_naive();

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(26),
                Constraint::Fill(1),
            ])
            .split(area);

        let current_streak = data.current_streak();
        let longest_streak = data.longest_streak();

        let mut lines: Vec<Line> = vec![
            Line::from(vec![Span::styled("WRITING HABITS", theme::selected())]),
            Line::from(""),
            Line::from(vec![
                Span::styled("streak  ", theme::dimmed()),
                Span::styled(format!("{} days current", current_streak), theme::normal()),
                Span::styled("  ·  ", theme::dimmed()),
                Span::styled(format!("{} days longest", longest_streak), theme::dimmed()),
            ]),
            Line::from(""),
        ];

        // Calendar heatmap
        lines.push(Line::from(vec![Span::styled("last 5 weeks", theme::dimmed())]));
        lines.push(Line::from(vec![Span::styled("Mo  Tu  We  Th  Fr  Sa  Su", theme::dimmed())]));

        for week in calendar_rows(&data.entry_dates) {
            let mut spans: Vec<Span> = Vec::new();
            for (date, has_entry) in &week {
                if *date > today {
                    spans.push(Span::styled("    ", theme::dimmed()));
                } else if *has_entry {
                    spans.push(Span::styled("▪   ", Style::default().fg(theme::LAVENDER)));
                } else {
                    spans.push(Span::styled("·   ", theme::dimmed()));
                }
            }
            lines.push(Line::from(spans));
        }

        lines.push(Line::from(""));

        // Active hours (top 8, sorted by hour for readability)
        if !data.entry_hours.is_empty() {
            let mut hour_counts = [0usize; 24];
            for &h in &data.entry_hours {
                if h < 24 { hour_counts[h as usize] += 1; }
            }
            let max_count = *hour_counts.iter().max().unwrap_or(&1).max(&1);

            let mut hour_vec: Vec<(usize, usize)> = hour_counts.iter().enumerate()
                .filter(|(_, &c)| c > 0)
                .map(|(h, &c)| (h, c))
                .collect();
            hour_vec.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
            hour_vec.truncate(8);
            hour_vec.sort_by_key(|(h, _)| *h);

            lines.push(Line::from(vec![Span::styled("active hours", theme::dimmed())]));
            for (h, count) in hour_vec {
                let bar_len = count * 20 / max_count;
                let bar = "█".repeat(bar_len);
                lines.push(Line::from(vec![
                    Span::styled(format!("{:2}h  ", h), theme::dimmed()),
                    Span::styled(bar, Style::default().fg(theme::LAVENDER)),
                    Span::styled(format!(" {}", count), theme::normal()),
                ]));
            }
        }

        lines.push(Line::from(""));
        lines.push(Line::from(vec![Span::styled("esc to go back", theme::dimmed())]));

        let inner = chunks[1].inner(Margin { horizontal: 4, vertical: 0 });
        frame.render_widget(
            Paragraph::new(lines)
                .block(Block::default()
                    .borders(Borders::BOTTOM)
                    .border_style(Style::default().fg(theme::SURFACE0)))
                .alignment(Alignment::Left),
            inner,
        );
    }

    fn handle_input(&mut self, key: KeyEvent) -> Action {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => Action::Pop,
            _ => Action::None,
        }
    }
}
```

- [ ] **Step 2: Register module**

In `src/screens/mod.rs`, add:

```rust
pub mod writing_habits;
```

- [ ] **Step 3: Build and verify**

```bash
cargo build 2>&1
```

Expected: clean build.

- [ ] **Step 4: Commit**

```bash
git add src/screens/writing_habits.rs src/screens/mod.rs
git commit -m "feat: add writing habits sub-screen with streak, calendar heatmap, and active hours"
```

---

## Task 6: Word Frequency sub-screen

**Files:**
- Create: `src/screens/word_freq.rs`
- Modify: `src/screens/mod.rs`

- [ ] **Step 1: Create word_freq.rs**

Create `src/screens/word_freq.rs`:

```rust
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Margin},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use crate::{config::Config, screen::{Action, Screen}, stats, theme};

pub struct WordFreqScreen {
    config: Config,
}

impl WordFreqScreen {
    pub fn new(config: Config) -> Self {
        Self { config }
    }
}

impl Screen for WordFreqScreen {
    fn render(&mut self, frame: &mut Frame) {
        let area = frame.area();
        frame.render_widget(Block::default().style(theme::base_block()), area);

        let data = stats::compute_rich(&self.config.notes_dir);

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(26),
                Constraint::Fill(1),
            ])
            .split(area);

        let mut lines: Vec<Line> = vec![
            Line::from(vec![Span::styled("WORD FREQUENCY", theme::selected())]),
            Line::from(""),
        ];

        if data.top_words.is_empty() {
            lines.push(Line::from(vec![Span::styled("  no data yet", theme::dimmed())]));
        } else {
            let max_count = data.top_words.first().map(|(_, c)| *c).unwrap_or(1).max(1);
            for (i, (word, count)) in data.top_words.iter().take(20).enumerate() {
                let bar_len = count * 20 / max_count;
                let bar = "█".repeat(bar_len);
                lines.push(Line::from(vec![
                    Span::styled(format!("{:2}. ", i + 1), theme::dimmed()),
                    Span::styled(format!("{:<14} ", word), theme::normal()),
                    Span::styled(bar, Style::default().fg(theme::LAVENDER)),
                    Span::styled(format!(" {}", count), theme::dimmed()),
                ]));
            }
        }

        lines.push(Line::from(""));
        lines.push(Line::from(vec![Span::styled("esc to go back", theme::dimmed())]));

        let inner = chunks[1].inner(Margin { horizontal: 4, vertical: 0 });
        frame.render_widget(
            Paragraph::new(lines)
                .block(Block::default()
                    .borders(Borders::BOTTOM)
                    .border_style(Style::default().fg(theme::SURFACE0)))
                .alignment(Alignment::Left),
            inner,
        );
    }

    fn handle_input(&mut self, key: KeyEvent) -> Action {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => Action::Pop,
            _ => Action::None,
        }
    }
}
```

- [ ] **Step 2: Register module**

In `src/screens/mod.rs`, add:

```rust
pub mod word_freq;
```

- [ ] **Step 3: Build and verify**

```bash
cargo build 2>&1
```

Expected: clean build.

- [ ] **Step 4: Commit**

```bash
git add src/screens/word_freq.rs src/screens/mod.rs
git commit -m "feat: add word frequency sub-screen showing top 20 words with bar chart"
```

---

## Task 7: Stats splash screen + sub-menu navigator

**Files:**
- Modify: `src/screens/stats.rs`

This task replaces the existing `StatsScreen` entirely. The new version shows a data overview (splash) and navigates to the four sub-screens created in Tasks 3–6.

- [ ] **Step 1: Rewrite stats.rs**

Replace the entire content of `src/screens/stats.rs`:

```rust
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Margin},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use chrono::{Duration, Local};
use crate::{config::Config, screen::{Action, Screen}, stats, theme};
use crate::screens::{
    mood_stats::MoodStatsScreen,
    dream_stats::DreamStatsScreen,
    writing_habits::WritingHabitsScreen,
    word_freq::WordFreqScreen,
};

const SUB_SCREENS: &[(&str, char)] = &[
    ("mood stats",     'm'),
    ("dream stats",    'd'),
    ("writing habits", 'w'),
    ("word frequency", 'f'),
];

pub struct StatsScreen {
    config: Config,
    selected: usize,
}

impl StatsScreen {
    pub fn new(config: Config) -> Self {
        Self { config, selected: 0 }
    }

    fn activate(&self) -> Action {
        match self.selected {
            0 => Action::Push(Box::new(MoodStatsScreen::new(self.config.clone()))),
            1 => Action::Push(Box::new(DreamStatsScreen::new(self.config.clone()))),
            2 => Action::Push(Box::new(WritingHabitsScreen::new(self.config.clone()))),
            3 => Action::Push(Box::new(WordFreqScreen::new(self.config.clone()))),
            _ => Action::None,
        }
    }
}

fn sparkline(scores: &[u64]) -> String {
    let blocks = ["▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"];
    scores.iter()
        .map(|&s| blocks[((s as usize).saturating_sub(1)).min(7)])
        .collect::<Vec<_>>()
        .join("")
}

impl Screen for StatsScreen {
    fn render(&mut self, frame: &mut Frame) {
        let area = frame.area();
        frame.render_widget(Block::default().style(theme::base_block()), area);

        let data = stats::compute_rich(&self.config.notes_dir);
        let counts = stats::count_by_category(&self.config.notes_dir);

        // 7-day combined mood sparkline (average of before+after)
        let cutoff = Local::now().date_naive() - Duration::days(7);
        let mood_7d: Vec<u64> = data.mood_entries.iter()
            .filter(|e| e.date >= cutoff)
            .flat_map(|e| {
                let mut v = Vec::new();
                if let Some(b) = e.before { v.push(b as u64); }
                if let Some(a) = e.after { v.push(a as u64); }
                v
            })
            .collect();

        let spark_7d = if mood_7d.is_empty() {
            "no data".to_string()
        } else {
            sparkline(&mood_7d)
        };

        let top5: Vec<String> = data.top_words.iter().take(5)
            .map(|(w, c)| format!("{} ({})", w, c))
            .collect();
        let top5_str = if top5.is_empty() {
            "no data yet".to_string()
        } else {
            top5.join("  ·  ")
        };

        let avg_words = if data.total_entries() > 0 {
            data.total_words / data.total_entries()
        } else {
            0
        };

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(20),
                Constraint::Fill(1),
            ])
            .split(area);

        let mut lines: Vec<Line> = vec![
            Line::from(vec![Span::styled("STATS", theme::selected())]),
            Line::from(""),
            Line::from(vec![
                Span::styled("entries  ", theme::dimmed()),
                Span::styled("monitoring ", theme::dimmed()),
                Span::styled(counts[0].to_string(), theme::normal()),
                Span::styled("  lists ", theme::dimmed()),
                Span::styled(counts[1].to_string(), theme::normal()),
                Span::styled("  dreams ", theme::dimmed()),
                Span::styled(counts[2].to_string(), theme::normal()),
                Span::styled("  freeform ", theme::dimmed()),
                Span::styled(counts[3].to_string(), theme::normal()),
            ]),
            Line::from(vec![
                Span::styled("words    ", theme::dimmed()),
                Span::styled(stats::format_number(data.total_words), theme::normal()),
                Span::styled(" total  ·  ", theme::dimmed()),
                Span::styled(format!("{} avg/entry", avg_words), theme::normal()),
            ]),
            Line::from(vec![
                Span::styled("mood 7d  ", theme::dimmed()),
                Span::styled(spark_7d, Style::default().fg(theme::LAVENDER)),
            ]),
            Line::from(vec![
                Span::styled("top 5    ", theme::dimmed()),
                Span::styled(top5_str, theme::normal()),
            ]),
            Line::from(""),
        ];

        for (i, (label, shortcut)) in SUB_SCREENS.iter().enumerate() {
            let is_sel = i == self.selected;
            let style = if is_sel { theme::selected() } else { theme::normal() };
            let arrow = if is_sel { "→  " } else { "   " };
            let pad = " ".repeat(20_usize.saturating_sub(label.len()));
            lines.push(Line::from(vec![
                Span::styled(arrow, style),
                Span::styled(*label, style),
                Span::styled(format!("{}{}", pad, shortcut), theme::dimmed()),
            ]));
        }

        lines.push(Line::from(""));
        lines.push(Line::from(vec![
            Span::styled("j/k · enter · or press shortcut · esc to go back", theme::dimmed()),
        ]));

        let inner = chunks[1].inner(Margin { horizontal: 4, vertical: 0 });
        frame.render_widget(
            Paragraph::new(lines)
                .block(Block::default()
                    .borders(Borders::BOTTOM)
                    .border_style(Style::default().fg(theme::SURFACE0)))
                .alignment(Alignment::Left),
            inner,
        );
    }

    fn handle_input(&mut self, key: KeyEvent) -> Action {
        match key.code {
            KeyCode::Char('j') | KeyCode::Down => {
                self.selected = (self.selected + 1) % SUB_SCREENS.len();
                Action::None
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.selected = self.selected.saturating_sub(1);
                Action::None
            }
            KeyCode::Enter => self.activate(),
            KeyCode::Esc | KeyCode::Char('q') => Action::Pop,
            KeyCode::Char(c) => {
                if let Some(i) = SUB_SCREENS.iter().position(|s| s.1 == c) {
                    self.selected = i;
                    self.activate()
                } else {
                    Action::None
                }
            }
            _ => Action::None,
        }
    }
}
```

- [ ] **Step 2: Build and verify**

```bash
cargo build 2>&1
```

Expected: clean build. The old `WINDOWS` constant and window-toggle logic are gone; that functionality now lives in `MoodStatsScreen`.

- [ ] **Step 3: Run full test suite**

```bash
cargo test 2>&1
```

Expected: all tests pass.

- [ ] **Step 4: Commit**

```bash
git add src/screens/stats.rs
git commit -m "feat: refactor stats screen into splash overview with navigable sub-menu"
```
