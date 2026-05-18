use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Margin},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use crate::{config::Config, notes, screen::{Action, AfterNvim, Screen}, theme};

const TYPES: &[(&str, &str)] = &[
    ("checklist", "- [ ] "),
    ("regular",   "- "),
];

pub struct ListTypePicker {
    note_name: String,
    config: Config,
    selected: usize,
}

impl ListTypePicker {
    pub fn new(note_name: String, config: Config) -> Self {
        Self { note_name, config, selected: 0 }
    }

    fn confirm(&self) -> Action {
        let (_, seed) = TYPES[self.selected];
        let path = notes::note_path(&self.config.notes_dir, "lists", &self.note_name);
        notes::write_file(&path, &format!("# {}\n\n{}", self.note_name, seed)).ok();
        Action::OpenNvim { path, read_only: false, jump_to_end: true, after: AfterNvim::PopToRoot }
    }
}

impl Screen for ListTypePicker {
    fn render(&mut self, frame: &mut Frame) {
        let area = frame.area();
        frame.render_widget(Block::default().style(theme::base_block()), area);

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(6),
                Constraint::Fill(1),
            ])
            .split(area);

        let mut lines: Vec<Line> = vec![
            Line::from(vec![Span::styled("LIST TYPE:", theme::selected())]),
            Line::from(""),
        ];

        for (i, (label, seed)) in TYPES.iter().enumerate() {
            let is_sel = i == self.selected;
            let style = if is_sel { theme::selected() } else { theme::normal() };
            let arrow = if is_sel { "→  " } else { "   " };
            lines.push(Line::from(vec![
                Span::styled(arrow, style),
                Span::styled(*label, style),
                Span::styled(format!("  ({}…)", seed.trim()), theme::dimmed()),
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
                self.selected = (self.selected + 1) % TYPES.len();
                Action::None
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.selected = self.selected.saturating_sub(1);
                Action::None
            }
            KeyCode::Enter | KeyCode::Char(' ') => self.confirm(),
            KeyCode::Esc => Action::Pop,
            _ => Action::None,
        }
    }
}
