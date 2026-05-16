use std::path::Path;
use crate::notes::{count_words_in_text, parse_mood_score};

#[derive(Debug, Default)]
pub struct NoteStats {
    pub total_entries: usize,
    pub total_words: usize,
    pub mood_scores: Vec<u8>, // only numeric 1-10 values
}

impl NoteStats {
    pub fn avg_words_per_entry(&self) -> usize {
        if self.total_entries == 0 { 0 } else { self.total_words / self.total_entries }
    }

    pub fn avg_mood(&self) -> Option<f32> {
        if self.mood_scores.is_empty() {
            None
        } else {
            let sum: u32 = self.mood_scores.iter().map(|&s| s as u32).sum();
            Some(sum as f32 / self.mood_scores.len() as f32)
        }
    }
}

pub fn compute(notes_dir: &Path) -> NoteStats {
    let categories = ["monitoring", "lists", "dreams", "freeform"];
    let mut stats = NoteStats::default();

    for cat in categories {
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
                if let Some(score) = parse_mood_score(line) {
                    stats.mood_scores.push(score);
                }
            }
        }
    }
    stats
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn tmp() -> TempDir { tempfile::tempdir().unwrap() }

    fn write(dir: &TempDir, category: &str, name: &str, content: &str) {
        let cat_dir = dir.path().join(category);
        fs::create_dir_all(&cat_dir).unwrap();
        fs::write(cat_dir.join(format!("{}.md", name)), content).unwrap();
    }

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
}
