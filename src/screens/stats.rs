use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Margin},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use crate::{config::Config, screen::{Action, Screen}, stats, theme};

pub struct StatsScreen {
    config: Config,
    window: usize, // index into WINDOWS
}

const WINDOWS: &[usize] = &[7, 14, 30];

impl StatsScreen {
    pub fn new(config: Config) -> Self {
        Self { config, window: 0 }
    }
}

impl Screen for StatsScreen {
    fn render(&mut self, frame: &mut Frame) {
        let area = frame.area();
        frame.render_widget(Block::default().style(theme::base_block()), area);

        let data = stats::compute(&self.config.notes_dir);
        let window = WINDOWS[self.window];

        // Take last `window` mood scores for the sparkline
        let chart_scores: Vec<u64> = data.mood_scores
            .iter()
            .rev()
            .take(window)
            .rev()
            .map(|&s| s as u64)
            .collect();

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(16),
                Constraint::Fill(1),
            ])
            .split(area);

        let avg_mood_str = data
            .avg_mood()
            .map(|m| format!("{:.1}", m))
            .unwrap_or_else(|| "N/A".to_string());

        let avg_color = data.avg_mood().map_or(theme::OVERLAY0, |m| {
            if m >= 7.0 { theme::GREEN } else if m >= 4.0 { theme::LAVENDER } else { theme::RED }
        });

        let mut lines: Vec<Line> = vec![
            Line::from(vec![Span::styled("STATS", theme::selected())]),
            Line::from(""),
            Line::from(vec![
                Span::styled("entries   ", theme::dimmed()),
                Span::styled(data.total_entries.to_string(), theme::normal()),
            ]),
            Line::from(vec![
                Span::styled("words     ", theme::dimmed()),
                Span::styled(data.total_words.to_string(), theme::normal()),
            ]),
            Line::from(vec![
                Span::styled("avg len   ", theme::dimmed()),
                Span::styled(format!("{} words", data.avg_words_per_entry()), theme::normal()),
            ]),
            Line::from(vec![
                Span::styled("avg mood  ", theme::dimmed()),
                Span::styled(avg_mood_str, Style::default().fg(avg_color)),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled(
                    format!("mood · last {} readings", window),
                    theme::dimmed(),
                ),
            ]),
        ];

        if chart_scores.is_empty() {
            lines.push(Line::from(vec![Span::styled("  no mood data yet", theme::dimmed())]));
        } else {
            let bars: String = chart_scores
                .iter()
                .map(|&s| {
                    let blocks = ["▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"];
                    let idx = ((s as usize).saturating_sub(1)).min(7);
                    blocks[idx]
                })
                .collect::<Vec<_>>()
                .join("");
            lines.push(Line::from(vec![Span::styled(bars, Style::default().fg(theme::LAVENDER))]));
        }

        lines.push(Line::from(""));
        lines.push(Line::from(vec![
            Span::styled(
                format!("t to toggle window ({}/{})", self.window + 1, WINDOWS.len()),
                theme::dimmed(),
            ),
        ]));

        let inner = chunks[1].inner(Margin { horizontal: 4, vertical: 0 });
        frame.render_widget(
            Paragraph::new(lines)
                .block(
                    Block::default()
                        .borders(Borders::BOTTOM)
                        .border_style(Style::default().fg(theme::SURFACE0)),
                )
                .alignment(Alignment::Left),
            inner,
        );
    }

    fn handle_input(&mut self, key: KeyEvent) -> Action {
        match key.code {
            KeyCode::Char('t') => {
                self.window = (self.window + 1) % WINDOWS.len();
                Action::None
            }
            KeyCode::Esc | KeyCode::Char('q') => Action::Pop,
            _ => Action::None,
        }
    }
}
