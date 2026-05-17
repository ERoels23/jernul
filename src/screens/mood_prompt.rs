use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Margin},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use std::path::PathBuf;
use crate::{config::Config, notes, screen::{Action, AfterNvim, Screen}, theme};

pub enum MoodKind {
    Pre,
    Post,
}

pub struct MoodPrompt {
    kind: MoodKind,
    path: PathBuf,
    input: String,
    config: Config,
}

impl MoodPrompt {
    pub fn pre(path: PathBuf, config: Config) -> Self {
        Self { kind: MoodKind::Pre, path, input: String::new(), config }
    }

    pub fn post(path: PathBuf, config: Config) -> Self {
        Self { kind: MoodKind::Post, path, input: String::new(), config }
    }

    fn label(&self) -> &str {
        match self.kind {
            MoodKind::Pre  => "Mood before:",
            MoodKind::Post => "Mood after: ",
        }
    }

    fn confirm(&mut self) -> Action {
        let value = if self.input.trim().is_empty() {
            "N/A".to_string()
        } else {
            self.input.trim().to_string()
        };

        match self.kind {
            MoodKind::Pre => {
                let header = format!(
                    "## {}\n**Mood before:** {}\n",
                    chrono::Local::now().format("%H:%M"),
                    value
                );
                notes::append_to_file(&self.path, &header).ok();
                let post = Box::new(MoodPrompt::post(self.path.clone(), self.config.clone()));
                Action::OpenNvim {
                    path: self.path.clone(),
                    read_only: false,
                    jump_to_end: true,
                    after: AfterNvim::Push(post),
                }
            }
            MoodKind::Post => {
                let footer = format!("**Mood after:** {}\n\n---\n\n", value);
                notes::append_to_file(&self.path, &footer).ok();
                Action::PopToRoot
            }
        }
    }
}

impl Screen for MoodPrompt {
    fn render(&mut self, frame: &mut Frame) {
        let area = frame.area();
        frame.render_widget(Block::default().style(theme::base_block()), area);

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(5),
                Constraint::Length(1),
                Constraint::Fill(1),
            ])
            .split(area);

        let lines = vec![
            Line::from(vec![Span::styled(self.label(), theme::selected())]),
            Line::from(""),
            Line::from(vec![
                Span::styled("→ ", theme::selected()),
                Span::styled(self.input.as_str(), theme::normal()),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled("1–10, free text, or enter for N/A", theme::dimmed()),
            ]),
        ];

        let content_area = chunks[1].inner(Margin { horizontal: 4, vertical: 0 });
        frame.render_widget(
            Paragraph::new(lines).alignment(Alignment::Left),
            content_area,
        );

        let sep_area = chunks[2].inner(Margin { horizontal: 4, vertical: 0 });
        frame.render_widget(
            Block::default()
                .borders(Borders::TOP)
                .border_style(Style::default().fg(theme::SURFACE0)),
            sep_area,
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
