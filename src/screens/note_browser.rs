use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Margin},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use std::path::PathBuf;
use crate::{config::Config, notes, screen::{Action, AfterNvim, Screen}, stats::{self, CATEGORY_NAMES}, theme};

enum Level {
    Categories,
    Notes { category: String, all_notes: Vec<PathBuf> },
}

pub struct NoteBrowser {
    config: Config,
    level: Level,
    selected: usize,
    scroll_offset: usize,
    filter: String,
    filtering: bool,
    pending_delete: bool,
}

impl NoteBrowser {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            level: Level::Categories,
            selected: 0,
            scroll_offset: 0,
            filter: String::new(),
            filtering: false,
            pending_delete: false,
        }
    }

    fn visible_notes<'a>(&self, all: &'a [PathBuf]) -> Vec<&'a PathBuf> {
        if self.filter.is_empty() {
            all.iter().collect()
        } else {
            all.iter()
                .filter(|p| {
                    p.file_stem()
                        .and_then(|s| s.to_str())
                        .map_or(false, |s| s.contains(self.filter.as_str()))
                })
                .collect()
        }
    }

    fn note_display_name(path: &PathBuf, category: &str) -> String {
        if category == "dreams" {
            if let Some(summary) = notes::read_dream_summary(path) {
                return summary;
            }
        }
        path.file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown")
            .to_string()
    }
}

impl Screen for NoteBrowser {
    fn render(&mut self, frame: &mut Frame) {
        let area = frame.area();
        frame.render_widget(Block::default().style(theme::base_block()), area);

        // Categories: centered fixed-height box
        if matches!(self.level, Level::Categories) {
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Fill(1),
                    Constraint::Length(14),
                    Constraint::Fill(1),
                ])
                .split(area);
            let inner = chunks[1].inner(Margin { horizontal: 4, vertical: 0 });
            let counts = stats::count_by_category(&self.config.notes_dir);
            let mut ls = vec![
                Line::from(vec![Span::styled("VIEW NOTES · SELECT CATEGORY", theme::selected())]),
                Line::from(""),
            ];
            for (i, cat) in CATEGORY_NAMES.iter().enumerate() {
                let is_sel = i == self.selected;
                let style = if is_sel { theme::selected() } else { theme::normal() };
                let arrow = if is_sel { "→  " } else { "   " };
                let pad = " ".repeat(16_usize.saturating_sub(cat.len()));
                ls.push(Line::from(vec![
                    Span::styled(arrow, style),
                    Span::styled(*cat, style),
                    Span::styled(format!("{}{}", pad, counts[i]), theme::dimmed()),
                ]));
            }
            ls.push(Line::from(""));
            ls.push(Line::from(vec![
                Span::styled("j/k · enter · esc to go back", theme::dimmed()),
            ]));
            frame.render_widget(
                Paragraph::new(ls)
                    .block(
                        Block::default()
                            .borders(Borders::BOTTOM)
                            .border_style(Style::default().fg(theme::SURFACE0)),
                    )
                    .alignment(Alignment::Left),
                inner,
            );
            return;
        }

        // Notes: full-height scrollable list — clone to release borrow before mutating scroll_offset
        let (category, all_notes) = match &self.level {
            Level::Notes { category, all_notes } => (category.clone(), all_notes.clone()),
            Level::Categories => unreachable!(),
        };

        let inner = area.inner(Margin { horizontal: 4, vertical: 0 });
        // 2 header lines (title + blank) + 2 footer lines (blank + hint) = 4 reserved
        let list_height = (inner.height as usize).saturating_sub(4);

        let visible = self.visible_notes(&all_notes);
        let count = visible.len();
        let sel = self.selected.min(count.saturating_sub(1));

        if sel < self.scroll_offset {
            self.scroll_offset = sel;
        } else if list_height > 0 && sel >= self.scroll_offset + list_height {
            self.scroll_offset = sel + 1 - list_height;
        }

        let mut ls = vec![
            Line::from(vec![Span::styled(
                format!("VIEW NOTES · {}", category.to_uppercase()),
                theme::selected(),
            )]),
            Line::from(""),
        ];

        if visible.is_empty() {
            ls.push(Line::from(vec![Span::styled("  no notes found", theme::dimmed())]));
        } else {
            let end = (self.scroll_offset + list_height).min(count);
            for (i, path) in visible.iter().enumerate().skip(self.scroll_offset).take(end.saturating_sub(self.scroll_offset)) {
                let is_sel = i == sel;
                let style = if is_sel { theme::selected() } else { theme::normal() };
                let arrow = if is_sel { "→  " } else { "   " };
                let name = Self::note_display_name(path, &category);
                ls.push(Line::from(vec![
                    Span::styled(arrow, style),
                    Span::styled(name, style),
                ]));
            }
        }

        ls.push(Line::from(""));
        if self.pending_delete {
            let name = visible.get(sel)
                .map(|p| Self::note_display_name(p, &category))
                .unwrap_or_default();
            ls.push(Line::from(vec![
                Span::styled("delete ", Style::default().fg(theme::RED)),
                Span::styled(format!("\"{}\"", name), theme::normal()),
                Span::styled("? y to confirm, any other key to cancel", theme::dimmed()),
            ]));
        } else if self.filtering {
            ls.push(Line::from(vec![
                Span::styled("/", theme::selected()),
                Span::styled(self.filter.as_str(), theme::normal()),
                Span::styled("█", theme::selected()),
            ]));
        } else {
            ls.push(Line::from(vec![
                Span::styled("j/k · enter · d to delete · / to filter · esc to go back", theme::dimmed()),
            ]));
        }

        frame.render_widget(
            Paragraph::new(ls)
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
        // Filter input mode swallows most keys
        if self.filtering {
            match key.code {
                KeyCode::Enter | KeyCode::Esc => {
                    self.filtering = false;
                    self.selected = 0;
                    self.scroll_offset = 0;
                }
                KeyCode::Backspace => { self.filter.pop(); }
                KeyCode::Char(c) => { self.filter.push(c); }
                _ => {}
            }
            return Action::None;
        }

        // Delete confirmation mode
        if self.pending_delete {
            self.pending_delete = false;
            if matches!(key.code, KeyCode::Char('y') | KeyCode::Enter) {
                if let Level::Notes { category, all_notes } = &mut self.level {
                    let category = category.clone();
                    let visible: Vec<&PathBuf> = if self.filter.is_empty() {
                        all_notes.iter().collect()
                    } else {
                        all_notes.iter()
                            .filter(|p| p.file_stem().and_then(|s| s.to_str())
                                .map_or(false, |s| s.contains(self.filter.as_str())))
                            .collect()
                    };
                    if let Some(path) = visible.get(self.selected).copied().cloned() {
                        let _ = std::fs::remove_file(&path);
                        *all_notes = notes::list_notes(&self.config.notes_dir, &category)
                            .unwrap_or_default();
                        self.selected = self.selected.min(all_notes.len().saturating_sub(1));
                    }
                }
            }
            return Action::None;
        }

        match &self.level {
            Level::Categories => match key.code {
                KeyCode::Char('j') | KeyCode::Down => {
                    self.selected = (self.selected + 1) % CATEGORY_NAMES.len();
                    Action::None
                }
                KeyCode::Char('k') | KeyCode::Up => {
                    self.selected = self.selected.saturating_sub(1);
                    Action::None
                }
                KeyCode::Enter | KeyCode::Char(' ') => {
                    let category = CATEGORY_NAMES[self.selected].to_string();
                    let all_notes = notes::list_notes(&self.config.notes_dir, &category)
                        .unwrap_or_default();
                    self.level = Level::Notes { category, all_notes };
                    self.selected = 0;
                    self.scroll_offset = 0;
                    self.filter.clear();
                    Action::None
                }
                KeyCode::Esc => Action::Pop,
                _ => Action::None,
            },
            Level::Notes { all_notes, .. } => {
                let all_notes = all_notes.clone();
                let visible: Vec<&PathBuf> = self.visible_notes(&all_notes);
                let count = visible.len();

                match key.code {
                    KeyCode::Char('j') | KeyCode::Down => {
                        if count > 0 {
                            self.selected = (self.selected + 1) % count;
                        }
                        Action::None
                    }
                    KeyCode::Char('k') | KeyCode::Up => {
                        self.selected = self.selected.saturating_sub(1);
                        Action::None
                    }
                    KeyCode::Enter | KeyCode::Char(' ') => {
                        if count == 0 { return Action::None; }
                        let path = visible[self.selected].clone();
                        Action::OpenNvim { path, read_only: false, jump_to_end: false, after: AfterNvim::PopToRoot }
                    }
                    KeyCode::Char('d') | KeyCode::Char('x') | KeyCode::Char('r') => {
                        if count > 0 {
                            self.pending_delete = true;
                        }
                        Action::None
                    }
                    KeyCode::Char('/') => {
                        self.filtering = true;
                        self.filter.clear();
                        Action::None
                    }
                    KeyCode::Esc => {
                        self.level = Level::Categories;
                        self.selected = 0;
                        self.scroll_offset = 0;
                        self.filter.clear();
                        Action::None
                    }
                    _ => Action::None,
                }
            }
        }
    }
}
