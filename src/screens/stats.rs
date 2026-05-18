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
    data: stats::RichStats,
    counts: [usize; 5],
}

impl StatsScreen {
    pub fn new(config: Config) -> Self {
        let data = stats::compute_rich(&config.notes_dir);
        let counts = stats::count_by_category(&config.notes_dir);
        Self { config, selected: 0, data, counts }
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

        let data = &self.data;
        let counts = &self.counts;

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

        let inner_area = area.inner(Margin { horizontal: 1, vertical: 1 });
        let hint_split = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Fill(1), Constraint::Length(1)])
            .split(inner_area);
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(18),
                Constraint::Fill(1),
            ])
            .split(hint_split[0]);

        let mut lines: Vec<Line> = vec![
            Line::from(vec![Span::styled("STATS", theme::selected())]),
            Line::from(""),
            Line::from(vec![
                Span::styled("entries  ", theme::dimmed()),
                Span::styled("monitoring ", theme::category_color("monitoring")),
                Span::styled(counts[0].to_string(), theme::normal()),
                Span::styled("  lists ", theme::category_color("lists")),
                Span::styled(counts[1].to_string(), theme::normal()),
                Span::styled("  dreams ", theme::category_color("dreams")),
                Span::styled(counts[2].to_string(), theme::normal()),
                Span::styled("  freeform ", theme::category_color("freeform")),
                Span::styled(counts[3].to_string(), theme::normal()),
                Span::styled("  critical ", theme::category_color("critical")),
                Span::styled(counts[4].to_string(), theme::normal()),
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

        let inner = chunks[1].inner(Margin { horizontal: 4, vertical: 0 });
        frame.render_widget(
            Paragraph::new(lines)
                .block(Block::default()
                    .borders(Borders::BOTTOM)
                    .border_style(Style::default().fg(theme::SURFACE0)))
                .alignment(Alignment::Left),
            inner,
        );
        frame.render_widget(
            Paragraph::new(Line::from(Span::styled("j/k · enter · or press shortcut · esc to go back", theme::dimmed()))),
            hint_split[1].inner(Margin { horizontal: 4, vertical: 0 }),
        );
    }

    fn handle_input(&mut self, key: KeyEvent) -> Action {
        match key.code {
            KeyCode::Char('j') | KeyCode::Down => {
                self.selected = (self.selected + 1) % SUB_SCREENS.len();
                Action::None
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.selected = self.selected.checked_sub(1).unwrap_or(SUB_SCREENS.len() - 1);
                Action::None
            }
            KeyCode::Enter | KeyCode::Char(' ') => self.activate(),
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
