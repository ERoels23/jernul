use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Margin},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use crate::{config::Config, notes, screen::{Action, AfterNvim, Screen}, theme};

const TOPICS: &[&str] = &["fun", "horny", "scary", "paralysis", "weird"];
const TOTAL_STEPS: usize = 4;

pub struct DreamQuestions {
    config: Config,
    step: usize,
    answers: Vec<String>,   // [mood, summary, people]
    input: String,
    topic_cursor: usize,
    topic_selected: [bool; 5],
}

impl DreamQuestions {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            step: 0,
            answers: Vec::new(),
            input: String::new(),
            topic_cursor: 0,
            topic_selected: [false; 5],
        }
    }

    fn current_question(&self) -> &'static str {
        match self.step {
            0 => "Mood upon waking?",
            1 => "One-sentence summary:",
            3 => "Notable people: (comma-separated, or enter to skip)",
            _ => unreachable!(),
        }
    }

    fn confirm_text(&mut self) -> Action {
        let value = if self.input.trim().is_empty() {
            "N/A".to_string()
        } else {
            self.input.trim().to_string()
        };
        self.answers.push(value);
        self.input.clear();

        if self.step == 3 {
            self.build_note()
        } else {
            self.step += 1;
            Action::None
        }
    }

    fn confirm_topics(&mut self) -> Action {
        self.step += 1;
        Action::None
    }

    fn build_note(&self) -> Action {
        let topics: Vec<&str> = TOPICS
            .iter()
            .enumerate()
            .filter(|(i, _)| self.topic_selected[*i])
            .map(|(_, &t)| t)
            .collect();
        let topics_str = if topics.is_empty() {
            "none".to_string()
        } else {
            topics.join(", ")
        };

        let path = notes::today_dreams_path(&self.config.notes_dir);
        let header = format!(
            "# {}\n\n**Mood on waking:** {}\n**Summary:** {}\n**Topics:** {}\n**People:** {}\n\n---\n\n",
            chrono::Local::now().format("%Y-%m-%d"),
            self.answers[0],
            self.answers[1],
            topics_str,
            self.answers[2],
        );
        notes::write_file(&path, &header).ok();
        Action::OpenNvim { path, read_only: false, jump_to_end: true, after: AfterNvim::PopToRoot }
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
                Constraint::Length(9),
                Constraint::Length(1),
                Constraint::Fill(1),
            ])
            .split(area);

        let progress = format!("DREAM LOG · {}/{}", self.step + 1, TOTAL_STEPS);

        let lines: Vec<Line> = if self.step == 2 {
            let mut ls = vec![
                Line::from(vec![Span::styled(progress, theme::selected())]),
                Line::from(""),
            ];
            for (i, &topic) in TOPICS.iter().enumerate() {
                let is_cursor = i == self.topic_cursor;
                let is_checked = self.topic_selected[i];
                let arrow = if is_cursor { "→ " } else { "  " };
                let checkbox = if is_checked { "[x] " } else { "[ ] " };
                let style = if is_cursor { theme::selected() } else { theme::normal() };
                ls.push(Line::from(vec![
                    Span::styled(arrow, theme::selected()),
                    Span::styled(checkbox, style),
                    Span::styled(topic, style),
                ]));
            }
            ls.push(Line::from(""));
            ls.push(Line::from(vec![Span::styled(
                "j/k · space to toggle · enter to confirm",
                theme::dimmed(),
            )]));
            ls
        } else {
            vec![
                Line::from(vec![Span::styled(progress, theme::selected())]),
                Line::from(""),
                Line::from(vec![Span::styled(self.current_question(), theme::normal())]),
                Line::from(""),
                Line::from(vec![
                    Span::styled("→ ", theme::selected()),
                    Span::styled(self.input.as_str(), theme::normal()),
                ]),
                Line::from(""),
                Line::from(vec![Span::styled(
                    "enter to continue · esc to go back",
                    theme::dimmed(),
                )]),
            ]
        };

        let content_area = chunks[1].inner(Margin { horizontal: 4, vertical: 0 });
        frame.render_widget(Paragraph::new(lines).alignment(Alignment::Left), content_area);

        let sep_area = chunks[2].inner(Margin { horizontal: 4, vertical: 0 });
        frame.render_widget(
            Block::default()
                .borders(Borders::TOP)
                .border_style(Style::default().fg(theme::SURFACE0)),
            sep_area,
        );
    }

    fn handle_input(&mut self, key: KeyEvent) -> Action {
        if self.step == 2 {
            match key.code {
                KeyCode::Char('j') | KeyCode::Down => {
                    self.topic_cursor = (self.topic_cursor + 1) % TOPICS.len();
                    Action::None
                }
                KeyCode::Char('k') | KeyCode::Up => {
                    self.topic_cursor = self.topic_cursor.saturating_sub(1);
                    Action::None
                }
                KeyCode::Char(' ') => {
                    self.topic_selected[self.topic_cursor] = !self.topic_selected[self.topic_cursor];
                    Action::None
                }
                KeyCode::Enter => self.confirm_topics(),
                KeyCode::Esc => Action::Pop,
                _ => Action::None,
            }
        } else {
            match key.code {
                KeyCode::Enter => self.confirm_text(),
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
}
