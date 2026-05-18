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

        let counts = stats::count_by_category(&self.config.notes_dir);

        let inner_area = area.inner(Margin { horizontal: 1, vertical: 1 });
        let hint_split = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Fill(1), Constraint::Length(1)])
            .split(inner_area);
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(CATEGORY_NAMES.len() as u16 + 3),
                Constraint::Fill(1),
            ])
            .split(hint_split[0]);

        let mut lines: Vec<Line> = vec![
            Line::from(vec![Span::styled("NEW NOTE · SELECT CATEGORY", theme::selected())]),
            Line::from(""),
        ];

        for (i, cat) in CATEGORY_NAMES.iter().enumerate() {
            let is_sel = i == self.selected;
            let indicator = if is_sel {
                Span::styled("■  ", Style::default().fg(theme::GREEN))
            } else {
                Span::styled("   ", theme::normal())
            };
            let pad = " ".repeat(16_usize.saturating_sub(cat.len()));
            lines.push(Line::from(vec![
                indicator,
                Span::styled(*cat, theme::category_color(cat)),
                Span::styled(format!("{}{}", pad, counts[i]), theme::dimmed()),
            ]));
        }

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
        frame.render_widget(
            Paragraph::new(Line::from(Span::styled("j/k · enter · esc to go back", theme::dimmed()))),
            hint_split[1].inner(Margin { horizontal: 4, vertical: 0 }),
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
