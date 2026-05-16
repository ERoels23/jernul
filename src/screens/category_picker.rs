use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Margin},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use crate::{config::Config, screen::{Action, Screen}, theme};

pub const CATEGORIES: &[&str] = &["monitoring", "lists", "dreams", "freeform"];

pub struct CategoryPicker {
    selected: usize,
    pub config: Config,
}

impl CategoryPicker {
    pub fn new(config: Config) -> Self {
        Self { selected: 0, config }
    }
}

impl Screen for CategoryPicker {
    fn render(&mut self, frame: &mut Frame) {
        let area = frame.area();
        frame.render_widget(Block::default().style(theme::base_block()), area);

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

        lines.push(Line::from(""));
        lines.push(Line::from(vec![
            Span::styled("j/k · enter · esc to go back", theme::dimmed()),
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
            KeyCode::Char('j') | KeyCode::Down => {
                self.selected = (self.selected + 1) % CATEGORIES.len();
                Action::None
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.selected = self.selected.saturating_sub(1);
                Action::None
            }
            KeyCode::Enter => {
                crate::categories::build_action(CATEGORIES[self.selected], &self.config)
            }
            KeyCode::Esc => Action::Pop,
            _ => Action::None,
        }
    }
}
