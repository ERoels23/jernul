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
    renaming: bool,
    rename_input: String,
}

fn supports_rename(category: &str) -> bool {
    matches!(category, "freeform" | "critical" | "lists")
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
            renaming: false,
            rename_input: String::new(),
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

        // Categories: centered fixed-height box
        if matches!(self.level, Level::Categories) {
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
            let inner = chunks[1].inner(Margin { horizontal: 4, vertical: 0 });
            let counts = stats::count_by_category(&self.config.notes_dir);
            let mut ls = vec![
                Line::from(vec![Span::styled("VIEW NOTES · SELECT CATEGORY", theme::selected())]),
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
                ls.push(Line::from(vec![
                    indicator,
                    Span::styled(*cat, theme::category_color(cat)),
                    Span::styled(format!("{}{}", pad, counts[i]), theme::dimmed()),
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
            frame.render_widget(
                Paragraph::new(Line::from(Span::styled("j/k · enter · esc to go back", theme::dimmed()))),
                hint_split[1].inner(Margin { horizontal: 4, vertical: 0 }),
            );
            return;
        }

        // Notes: full-height scrollable list — clone to release borrow before mutating scroll_offset
        let (category, all_notes) = match &self.level {
            Level::Notes { category, all_notes } => (category.clone(), all_notes.clone()),
            Level::Categories => unreachable!(),
        };

        let inner = area.inner(Margin { horizontal: 4, vertical: 1 });

        // Split: scrollable list (with bottom border) on top, pinned status line at bottom
        let parts = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Fill(1), Constraint::Length(1)])
            .split(inner);
        let list_area = parts[0];
        let status_area = parts[1];

        // list_area height - 1 (border) - 2 (title + blank) = rows available for items
        let list_height = (list_area.height as usize).saturating_sub(3);

        let visible = self.visible_notes(&all_notes);
        let count = visible.len();
        let sel = self.selected.min(count.saturating_sub(1));

        // With dividers between items, visible capacity is roughly half of list_height
        let item_capacity = (list_height + 1) / 2;
        if sel < self.scroll_offset {
            self.scroll_offset = sel;
        } else if item_capacity > 0 && sel >= self.scroll_offset + item_capacity {
            self.scroll_offset = sel + 1 - item_capacity;
        }

        let mut ls = vec![
            Line::from(vec![
                Span::styled("VIEW NOTES · ", theme::dimmed()),
                Span::styled(category.to_uppercase(), theme::category_color(&category)),
            ]),
            Line::from(""),
        ];

        if visible.is_empty() {
            ls.push(Line::from(vec![Span::styled("  no notes found", theme::dimmed())]));
        } else {
            let divider = Line::from(Span::styled(
                "─".repeat(inner.width as usize),
                Style::default().fg(theme::SURFACE0),
            ));
            let mut rendered = 0;
            let mut idx = self.scroll_offset;
            while idx < count && rendered < list_height {
                let path = &visible[idx];
                let is_sel = idx == sel;
                let style = if is_sel { theme::selected() } else { theme::normal() };
                let indicator = if is_sel { "→  " } else { "   " };
                let name = Self::note_display_name(path, &category);
                ls.push(Line::from(vec![
                    Span::styled(indicator, style),
                    Span::styled(name, style),
                ]));
                rendered += 1;
                if idx + 1 < count && rendered < list_height {
                    ls.push(divider.clone());
                    rendered += 1;
                }
                idx += 1;
            }
        }

        frame.render_widget(
            Paragraph::new(ls)
                .block(
                    Block::default()
                        .borders(Borders::BOTTOM)
                        .border_style(Style::default().fg(theme::SURFACE0)),
                )
                .alignment(Alignment::Left),
            list_area,
        );

        // Status line: always rendered in its own row, never scrolled away
        let status_line = if self.pending_delete {
            let name = visible.get(sel)
                .map(|p| Self::note_display_name(p, &category))
                .unwrap_or_default();
            Line::from(vec![
                Span::styled("delete ", Style::default().fg(theme::RED)),
                Span::styled(format!("\"{}\"", name), theme::normal()),
                Span::styled("? y to confirm, any other key to cancel", theme::dimmed()),
            ])
        } else if self.filtering {
            Line::from(vec![
                Span::styled("/", theme::selected()),
                Span::styled(self.filter.as_str(), theme::normal()),
                Span::styled("█", theme::selected()),
            ])
        } else if self.renaming {
            Line::from(vec![
                Span::styled("rename: ", theme::selected()),
                Span::styled(self.rename_input.as_str(), theme::normal()),
                Span::styled("█", theme::selected()),
            ])
        } else if supports_rename(&category) {
            Line::from(vec![Span::styled(
                "j/k · enter · d to delete · r to rename · / to filter · esc to go back",
                theme::dimmed(),
            )])
        } else {
            Line::from(vec![Span::styled(
                "j/k · enter · d to delete · / to filter · esc to go back",
                theme::dimmed(),
            )])
        };

        frame.render_widget(Paragraph::new(status_line), status_area);
    }

    fn handle_input(&mut self, key: KeyEvent) -> Action {
        // Filter input mode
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

        // Rename input mode
        if self.renaming {
            match key.code {
                KeyCode::Enter => {
                    let new_name = self.rename_input.trim().to_string();
                    if !new_name.is_empty() {
                        if let Level::Notes { category, all_notes } = &mut self.level {
                            let category = category.clone();
                            let visible: Vec<PathBuf> = if self.filter.is_empty() {
                                all_notes.clone()
                            } else {
                                all_notes.iter()
                                    .filter(|p| p.file_stem().and_then(|s| s.to_str())
                                        .map_or(false, |s| s.contains(self.filter.as_str())))
                                    .cloned()
                                    .collect()
                            };
                            if let Some(old_path) = visible.get(self.selected) {
                                if let Some(new_path) = old_path.parent()
                                    .map(|p| p.join(format!("{}.md", new_name)))
                                {
                                    if !new_path.exists() {
                                        let _ = std::fs::rename(old_path, &new_path);
                                    }
                                }
                                *all_notes = notes::list_notes(&self.config.notes_dir, &category)
                                    .unwrap_or_default();
                                self.selected = self.selected.min(all_notes.len().saturating_sub(1));
                            }
                        }
                    }
                    self.renaming = false;
                }
                KeyCode::Esc => { self.renaming = false; }
                KeyCode::Backspace => { self.rename_input.pop(); }
                KeyCode::Char(c) => { self.rename_input.push(c); }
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
                    self.selected = self.selected.checked_sub(1).unwrap_or(CATEGORY_NAMES.len() - 1);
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
            Level::Notes { all_notes, category } => {
                let all_notes = all_notes.clone();
                let category_str = category.clone();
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
                        self.selected = if count > 0 {
                            self.selected.checked_sub(1).unwrap_or(count - 1)
                        } else {
                            0
                        };
                        Action::None
                    }
                    KeyCode::Enter | KeyCode::Char(' ') => {
                        if count == 0 { return Action::None; }
                        let path = visible[self.selected].clone();
                        Action::OpenNvim { path, read_only: false, jump_to_end: false, after: AfterNvim::PopToRoot }
                    }
                    KeyCode::Char('r') => {
                        if count > 0 && supports_rename(&category_str) {
                            if let Some(path) = visible.get(self.selected) {
                                self.rename_input = path.file_stem()
                                    .and_then(|s| s.to_str())
                                    .unwrap_or("")
                                    .to_string();
                                self.renaming = true;
                            }
                        }
                        Action::None
                    }
                    KeyCode::Char('d') | KeyCode::Char('x') => {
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
