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
    range: DateRange,
    data: stats::RichStats,
}

impl MoodStatsScreen {
    pub fn new(config: Config) -> Self {
        let data = stats::compute_rich(&config.notes_dir);
        Self { range: DateRange::Days7, data }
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

        let data = &self.data;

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

        let inner_area = area.inner(Margin { horizontal: 1, vertical: 1 });
        let hint_split = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Fill(1), Constraint::Length(1)])
            .split(inner_area);
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(20),
                Constraint::Fill(1),
            ])
            .split(hint_split[0]);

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
            Paragraph::new(Line::from(Span::styled("t to cycle range · esc to go back", theme::dimmed()))),
            hint_split[1].inner(Margin { horizontal: 4, vertical: 0 }),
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
