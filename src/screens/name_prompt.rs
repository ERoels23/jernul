use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Margin},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use crate::{config::Config, notes, screen::{Action, AfterNvim, Screen}, theme};

pub struct NamePrompt {
    category: &'static str,
    config: Config,
    input: String,
}

impl NamePrompt {
    pub fn new(category: &'static str, config: Config) -> Self {
        Self { category, config, input: String::new() }
    }

    fn confirm(&self) -> Action {
        let name = if self.input.trim().is_empty() {
            notes::fallback_name()
        } else {
            self.input.trim().to_string()
        };

        match self.category {
            "lists" | "freeform" | "critical" => {
                let path = notes::note_path(&self.config.notes_dir, self.category, &name);
                notes::write_file(&path, &format!("# {}\n\n", name)).ok();
                Action::OpenNvim { path, read_only: false, jump_to_end: true, after: AfterNvim::PopToRoot }
            }
            _ => Action::None,
        }
    }
}

impl Screen for NamePrompt {
    fn render(&mut self, frame: &mut Frame) {
        let area = frame.area();

        let inner_area = area.inner(Margin { horizontal: 1, vertical: 1 });
        let hint_split = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Fill(1), Constraint::Length(1)])
            .split(inner_area);
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(4),
                Constraint::Fill(1),
            ])
            .split(hint_split[0]);

        let lines = vec![
            Line::from(vec![Span::styled(
                format!("NEW {} NOTE · NAME IT:", self.category.to_uppercase()),
                theme::selected(),
            )]),
            Line::from(""),
            Line::from(vec![
                Span::styled("→ ", theme::selected()),
                Span::styled(self.input.as_str(), theme::normal()),
            ]),
        ];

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
            Paragraph::new(Line::from(Span::styled(
                "enter to confirm · leave blank for date-time name · esc to go back",
                theme::dimmed(),
            ))),
            hint_split[1].inner(Margin { horizontal: 4, vertical: 0 }),
        );
    }

    fn handle_input(&mut self, key: KeyEvent) -> Action {
        match key.code {
            KeyCode::Enter => self.confirm(),
            KeyCode::Backspace => {
                self.input.pop();
                Action::None
            }
            KeyCode::Esc => Action::Pop,
            KeyCode::Char(c) => {
                self.input.push(c);
                Action::None
            }
            _ => Action::None,
        }
    }
}
