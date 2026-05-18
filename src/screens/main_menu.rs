use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Margin},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use crate::{config::Config, notes, screen::{Action, Screen}, stats, theme};

const ITEMS: &[(&str, char)] = &[
    ("quick monitoring", 'q'),
    ("new note",   'n'),
    ("view notes", 'v'),
    ("stats",      's'),
    ("last note",  'l'),
    ("data",       'd'),
];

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
            4 => crate::notes::load_last_note()
                    .map(|path| Action::OpenNvim {
                        path,
                        read_only: false,
                        jump_to_end: true,
                        after: crate::screen::AfterNvim::Stay,
                    })
                    .unwrap_or(Action::None),
            5 => Action::Push(Box::new(
                crate::screens::data::DataScreen::new(self.config.clone())
            )),
            _ => Action::None,
        }
    }
}

impl Screen for MainMenu {
    fn render(&mut self, frame: &mut Frame) {
        let area = frame.area();
        frame.render_widget(Block::default().style(theme::base_block()), area);

        let last_entry = notes::last_monitoring_entry(&self.config.notes_dir);
        let preview_rows = last_entry.as_ref().map_or(0, |lines| {
            (lines.len().min(10) * 2 + 1) as u16  // *2 headroom for wrapped lines + label
        });

        let note_stats = stats::compute(&self.config.notes_dir);

        let row_count = ITEMS.len() as u16 + 3; // items + quit + blank + hint
        let menu_height = row_count + 3;         // title + stats line + blank
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(menu_height),
                Constraint::Length(preview_rows),
                Constraint::Fill(1),
            ])
            .split(area);

        let mut lines: Vec<Line> = vec![
            Line::from(vec![Span::styled("J E R N U L", theme::selected())]),
            Line::from(vec![Span::styled(
                format!("{} notes · {} words",
                    note_stats.total_entries,
                    stats::format_number(note_stats.total_words),
                ),
                theme::dimmed(),
            )]),
            Line::from(""),
        ];

        for (i, (label, shortcut)) in ITEMS.iter().enumerate() {
            let is_sel = i == self.selected;
            let style = if is_sel { theme::selected() } else { theme::normal() };
            let arrow = if is_sel { "→  " } else { "   " };
            let pad = " ".repeat(22_usize.saturating_sub(label.len()));
            lines.push(Line::from(vec![
                Span::styled(arrow, style),
                Span::styled(*label, style),
                Span::styled(format!("{}{}", pad, shortcut), theme::dimmed()),
            ]));
        }

        lines.push(Line::from(vec![
            Span::styled("   quit", theme::dimmed()),
            Span::styled("               esc", theme::dimmed()),
        ]));
        lines.push(Line::from(""));
        lines.push(Line::from(vec![
            Span::styled("j/k · enter · or press shortcut key", theme::dimmed()),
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

        if let Some(entry) = last_entry {
            let mut preview: Vec<Line> = vec![
                Line::from(vec![Span::styled("last entry", theme::dimmed())]),
            ];
            for (i, line) in entry.iter().take(10).enumerate() {
                let style = if i == 0 { theme::selected() } else { theme::normal() };
                preview.push(Line::from(vec![Span::styled(line.as_str(), style)]));
            }
            let preview_area = chunks[2].inner(Margin { horizontal: 4, vertical: 0 });
            frame.render_widget(
                Paragraph::new(preview)
                    .alignment(Alignment::Left)
                    .wrap(ratatui::widgets::Wrap { trim: false }),
                preview_area,
            );
        }
    }

    fn handle_input(&mut self, key: KeyEvent) -> Action {
        match key.code {
            KeyCode::Char('j') | KeyCode::Down => {
                self.selected = (self.selected + 1) % ITEMS.len();
                Action::None
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.selected = self.selected.checked_sub(1).unwrap_or(ITEMS.len() - 1);
                Action::None
            }
            KeyCode::Enter | KeyCode::Char(' ') => self.activate(),
            KeyCode::Esc => Action::Quit,
            KeyCode::Char(c) => {
                if let Some(i) = ITEMS.iter().position(|item| item.1 == c) {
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
