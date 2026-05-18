use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Margin},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use crate::{config::Config, screen::{Action, Screen}, stats::{self, CATEGORY_NAMES}, theme};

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
                self.selected = (self.selected + 1) % CATEGORY_NAMES.len();
                Action::None
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.selected = self.selected.checked_sub(1).unwrap_or(CATEGORY_NAMES.len() - 1);
                Action::None
            }
            KeyCode::Enter | KeyCode::Char(' ') => {
                crate::categories::build_action(CATEGORY_NAMES[self.selected], &self.config)
            }
            KeyCode::Esc => Action::Pop,
            _ => Action::None,
        }
    }
}
