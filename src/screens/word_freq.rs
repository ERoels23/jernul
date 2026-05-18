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
    data: stats::RichStats,
}

impl WordFreqScreen {
    pub fn new(config: Config) -> Self {
        let data = stats::compute_rich(&config.notes_dir);
        Self { data }
    }
}

impl Screen for WordFreqScreen {
    fn render(&mut self, frame: &mut Frame) {
        let area = frame.area();

        let data = &self.data;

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
