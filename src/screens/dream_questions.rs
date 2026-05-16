use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Margin},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use crate::{config::Config, notes, screen::{Action, AfterNvim, Screen}, theme};

const QUESTIONS: &[&str] = &[
    "What time did you wake up?",
    "Give this dream a name:",
    "How vivid was it? (1-10, or enter to skip):",
];

pub struct DreamQuestions {
    config: Config,
    step: usize,
    answers: Vec<String>,
    input: String,
}

impl DreamQuestions {
    pub fn new(config: Config) -> Self {
        Self { config, step: 0, answers: Vec::new(), input: String::new() }
    }

    fn confirm(&mut self) -> Action {
        let value = if self.input.trim().is_empty() {
            "N/A".to_string()
        } else {
            self.input.trim().to_string()
        };
        self.answers.push(value);
        self.input.clear();

        if self.step < QUESTIONS.len() - 1 {
            self.step += 1;
            return Action::None;
        }

        // All questions answered — build note and open nvim
        let path = notes::today_dreams_path(&self.config.notes_dir);
        let header = format!(
            "# {}\n\n**Woke up:** {}\n**Dream:** {}\n**Vividness:** {}\n\n---\n\n",
            chrono::Local::now().format("%Y-%m-%d"),
            self.answers[0],
            self.answers[1],
            self.answers[2],
        );
        notes::write_file(&path, &header).ok();
        Action::OpenNvim { path, read_only: false, after: AfterNvim::PopToRoot }
    }
}

impl Screen for DreamQuestions {
    fn render(&mut self, frame: &mut Frame) {
        let area = frame.area();
        frame.render_widget(Block::default().style(theme::base_block()), area);

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(7),
                Constraint::Fill(1),
            ])
            .split(area);

        let progress = format!("DREAM LOG · {}/{}", self.step + 1, QUESTIONS.len());
        let question = QUESTIONS[self.step];

        let lines = vec![
            Line::from(vec![Span::styled(progress, theme::selected())]),
            Line::from(""),
            Line::from(vec![Span::styled(question, theme::normal())]),
            Line::from(""),
            Line::from(vec![
                Span::styled("→ ", theme::selected()),
                Span::styled(self.input.as_str(), theme::normal()),
            ]),
            Line::from(""),
            Line::from(vec![Span::styled("enter to continue · esc to go back", theme::dimmed())]),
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
