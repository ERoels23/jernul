use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Margin},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use chrono::{Duration, Local, NaiveDate, Datelike};
use crate::{config::Config, screen::{Action, Screen}, stats, theme};

pub struct WritingHabitsScreen {
    data: stats::RichStats,
}

impl WritingHabitsScreen {
    pub fn new(config: Config) -> Self {
        let data = stats::compute_rich(&config.notes_dir);
        Self { data }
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

        let data = &self.data;
        let today = Local::now().date_naive();

        let inner_area = area.inner(Margin { horizontal: 1, vertical: 1 });
        let hint_split = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Fill(1), Constraint::Length(1)])
            .split(inner_area);
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(24),
                Constraint::Fill(1),
            ])
            .split(hint_split[0]);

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
                .filter(|&(_, &c)| c > 0)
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
            Paragraph::new(Line::from(Span::styled("esc to go back", theme::dimmed()))),
            hint_split[1].inner(Margin { horizontal: 4, vertical: 0 }),
        );
    }

    fn handle_input(&mut self, key: KeyEvent) -> Action {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => Action::Pop,
            _ => Action::None,
        }
    }
}
