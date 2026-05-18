use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Margin},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use crate::{config::Config, notes, screen::{Action, Screen}, stats, theme};

const JOURNAL_ITEMS: &[(&str, char)] = &[
    ("quick monitoring", 'q'),
    ("new note",         'n'),
    ("view notes",       'v'),
];

const TOOL_ITEMS: &[(&str, char)] = &[
    ("stats", 's'),
    ("data",  'd'),
];

const TOTAL_ITEMS: usize = JOURNAL_ITEMS.len() + TOOL_ITEMS.len();

pub struct MainMenu {
    selected: usize,
    pub config: Config,
}

impl MainMenu {
    pub fn new(config: Config) -> Self {
        Self { selected: 0, config }
    }

    fn activate(&self) -> Action {
        match self.selected {
            0 => crate::categories::monitoring_action(&self.config),
            1 => Action::Push(Box::new(
                crate::screens::category_picker::CategoryPicker::new(self.config.clone())
            )),
            2 => Action::Push(Box::new(
                crate::screens::note_browser::NoteBrowser::new(self.config.clone())
            )),
            3 => Action::Push(Box::new(
                crate::screens::stats::StatsScreen::new(self.config.clone())
            )),
            4 => Action::Push(Box::new(
                crate::screens::data::DataScreen::new(self.config.clone())
            )),
            _ => Action::None,
        }
    }
}

const LOGO: [&str; 5] = [
    " ████  █████  ████   █   █  █   █  █    ",
    "    █  █      █  █   ██  █  █   █  █    ",
    "    █  ████   ████   █ █ █  █   █  █    ",
    "█   █  █      █ █    █  ██  █   █  █    ",
    " ███   █████  █  █   █   █   ███   █████",
];

impl Screen for MainMenu {
    fn border_title(&self) -> Option<&'static str> {
        None
    }

    fn render(&mut self, frame: &mut Frame) {
        let area = frame.area();

        let last_entry = notes::last_monitoring_entry(&self.config.notes_dir);
        let preview_rows = last_entry.as_ref().map_or(0, |lines| {
            (lines.len().min(10) + 1) as u16
        });
        let note_stats = stats::compute(&self.config.notes_dir);

        // Inner paragraph width: full area minus 4-char margins on each side
        let pw = area.width.saturating_sub(8) as usize;

        // 15 content lines + 1 bottom border = 16 (5-row logo replaces single title)
        let menu_height: u16 = 16;

        let inner_area = area.inner(Margin { horizontal: 1, vertical: 1 });
        let hint_split = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Fill(1), Constraint::Length(1)])
            .split(inner_area);
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(menu_height),
                Constraint::Length(preview_rows),
                Constraint::Fill(1),
            ])
            .split(hint_split[0]);

        let make_divider = |label: &str| -> Line {
            let fill = pw.saturating_sub(label.len() + 4);
            Line::from(Span::styled(
                format!("── {} {}", label, "─".repeat(fill)),
                theme::dimmed(),
            ))
        };

        let mut lines: Vec<Line> = LOGO.iter()
            .map(|row| Line::from(Span::styled(*row, Style::default().fg(theme::LAVENDER))))
            .collect();
        lines.extend([
            Line::from(Span::styled(
                format!("{} notes · {} words",
                    note_stats.total_entries,
                    stats::format_number(note_stats.total_words),
                ),
                theme::dimmed(),
            )),
            Line::from(""),
            make_divider("JOURNAL"),
        ]);

        for (i, (label, shortcut)) in JOURNAL_ITEMS.iter().enumerate() {
            let is_sel = i == self.selected;
            let indicator = if is_sel {
                Span::styled("■  ", Style::default().fg(theme::GREEN))
            } else {
                Span::styled("   ", theme::normal())
            };
            let style = if is_sel { theme::selected() } else { theme::normal() };
            let pad = " ".repeat(22_usize.saturating_sub(label.len()));
            lines.push(Line::from(vec![
                indicator,
                Span::styled(*label, style),
                Span::styled(format!("{}{}", pad, shortcut), theme::dimmed()),
            ]));
        }

        lines.push(Line::from(""));
        lines.push(make_divider("TOOLS"));

        for (i, (label, shortcut)) in TOOL_ITEMS.iter().enumerate() {
            let idx = JOURNAL_ITEMS.len() + i;
            let is_sel = idx == self.selected;
            let indicator = if is_sel {
                Span::styled("■  ", Style::default().fg(theme::GREEN))
            } else {
                Span::styled("   ", theme::normal())
            };
            let style = if is_sel { theme::selected() } else { theme::normal() };
            let pad = " ".repeat(22_usize.saturating_sub(label.len()));
            lines.push(Line::from(vec![
                indicator,
                Span::styled(*label, style),
                Span::styled(format!("{}{}", pad, shortcut), theme::dimmed()),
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
            Paragraph::new(Line::from(Span::styled(
                "j/k · enter · or press shortcut key · esc to quit",
                theme::dimmed(),
            ))),
            hint_split[1].inner(Margin { horizontal: 4, vertical: 0 }),
        );

        if let Some(entry) = last_entry {
            let preview_area = chunks[2].inner(Margin { horizontal: 2, vertical: 0 });
            let max_w = preview_area.width as usize;
            let mut preview: Vec<Line> = vec![
                Line::from(Span::styled("last entry", theme::dimmed())),
            ];
            for (i, line) in entry.iter().take(10).enumerate() {
                let style = if i == 0 { theme::selected() } else { theme::normal() };
                let truncated: String = line.chars().take(max_w).collect();
                preview.push(Line::from(Span::styled(truncated, style)));
            }
            frame.render_widget(
                Paragraph::new(preview).alignment(Alignment::Left),
                preview_area,
            );
        }
    }

    fn handle_input(&mut self, key: KeyEvent) -> Action {
        match key.code {
            KeyCode::Char('j') | KeyCode::Down => {
                self.selected = (self.selected + 1) % TOTAL_ITEMS;
                Action::None
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.selected = self.selected.checked_sub(1).unwrap_or(TOTAL_ITEMS - 1);
                Action::None
            }
            KeyCode::Enter | KeyCode::Char(' ') => self.activate(),
            KeyCode::Esc => Action::Quit,
            KeyCode::Char(c) => {
                let mut all_items = JOURNAL_ITEMS.iter().chain(TOOL_ITEMS.iter());
                if let Some(i) = all_items.position(|item| item.1 == c) {
                    self.selected = i;
                    self.activate()
                } else {
                    Action::None
                }
            }
            _ => Action::None,
        }
    }
}
