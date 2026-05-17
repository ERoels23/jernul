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

    // ── legacy tests ───────────────────────────────────────────────────────────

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
