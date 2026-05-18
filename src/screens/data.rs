use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Margin},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use std::path::PathBuf;
use crate::{config::Config, screen::{Action, Screen}, theme};

const ITEMS: &[(&str, char)] = &[
    ("export data", 'e'),
    ("import data", 'i'),
];

pub struct DataScreen {
    config: Config,
    selected: usize,
    status: Option<(String, bool)>,
}

impl DataScreen {
    pub fn new(config: Config) -> Self {
        Self { config, selected: 0, status: None }
    }

    fn do_export(&mut self) {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/tmp"));
        let default_path = home.join("jernul-backup.tar.gz");

        let output = std::process::Command::new("kdialog")
            .arg("--getsavefilename")
            .arg(&default_path)
            .output();

        let dest = match output {
            Ok(o) if o.status.success() => {
                let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
                if s.is_empty() { return; }
                PathBuf::from(s)
            }
            _ => return,
        };

        let parent = self.config.notes_dir.parent().unwrap_or(&self.config.notes_dir);
        let dirname = self.config.notes_dir.file_name().unwrap_or_default();

        let result = std::process::Command::new("tar")
            .arg("czf")
            .arg(&dest)
            .arg("-C")
            .arg(parent)
            .arg(dirname)
            .status();

        self.status = Some(match result {
            Ok(s) if s.success() => {
                let name = dest.file_name().and_then(|n| n.to_str()).unwrap_or("file");
                (format!("exported → {}", name), true)
            }
            Ok(s) => (format!("tar failed (exit {})", s.code().unwrap_or(-1)), false),
            Err(e) => (format!("error: {}", e), false),
        });
    }

    fn do_import(&mut self) {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/tmp"));

        let output = std::process::Command::new("kdialog")
            .arg("--getopenfilename")
            .arg(&home)
            .arg("*.tar.gz")
            .output();

        let src = match output {
            Ok(o) if o.status.success() => {
                let s = String::from_utf8_lossy(&o.stdout).trim().to_string();
                if s.is_empty() { return; }
                PathBuf::from(s)
            }
            _ => return,
        };

        let parent = self.config.notes_dir.parent().unwrap_or(&self.config.notes_dir);

        let result = std::process::Command::new("tar")
            .arg("xzf")
            .arg(&src)
            .arg("-C")
            .arg(parent)
            .status();

        self.status = Some(match result {
            Ok(s) if s.success() => ("import complete — restart jer to refresh".to_string(), true),
            Ok(s) => (format!("tar failed (exit {})", s.code().unwrap_or(-1)), false),
            Err(e) => (format!("error: {}", e), false),
        });
    }
}

impl Screen for DataScreen {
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
                Constraint::Length(6),
                Constraint::Fill(1),
            ])
            .split(hint_split[0]);

        let mut lines: Vec<Line> = vec![
            Line::from(vec![Span::styled("DATA", theme::selected())]),
            Line::from(""),
        ];

        for (i, (label, shortcut)) in ITEMS.iter().enumerate() {
            let is_sel = i == self.selected;
            let style = if is_sel { theme::selected() } else { theme::normal() };
            let arrow = if is_sel { "→  " } else { "   " };
            let pad = " ".repeat(20_usize.saturating_sub(label.len()));
            lines.push(Line::from(vec![
                Span::styled(arrow, style),
                Span::styled(*label, style),
                Span::styled(format!("{}{}", pad, shortcut), theme::dimmed()),
            ]));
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
        let hint_line = if let Some((msg, ok)) = &self.status {
            let color = if *ok { theme::LAVENDER } else { theme::RED };
            Line::from(Span::styled(msg.clone(), Style::default().fg(color)))
        } else {
            Line::from(Span::styled("j/k · enter · or press shortcut · esc to go back", theme::dimmed()))
        };
        frame.render_widget(
            Paragraph::new(hint_line),
            hint_split[1].inner(Margin { horizontal: 4, vertical: 0 }),
        );
    }

    fn handle_input(&mut self, key: KeyEvent) -> Action {
        match key.code {
            KeyCode::Char('j') | KeyCode::Down => {
                self.selected = (self.selected + 1) % ITEMS.len();
                self.status = None;
                Action::None
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.selected = self.selected.checked_sub(1).unwrap_or(ITEMS.len() - 1);
                self.status = None;
                Action::None
            }
            KeyCode::Enter | KeyCode::Char(' ') => {
                match self.selected {
                    0 => self.do_export(),
                    1 => self.do_import(),
                    _ => {}
                }
                Action::None
            }
            KeyCode::Char('e') => { self.do_export(); Action::None }
            KeyCode::Char('i') => { self.do_import(); Action::None }
            KeyCode::Esc | KeyCode::Char('q') => Action::Pop,
            _ => Action::None,
        }
    }
}
