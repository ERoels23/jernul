# Appearance Overhaul Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Redesign Jernul's visual identity with a full-window lavender border, JERNUL pill header on sub-screens, restructured main menu with section dividers, category colors, and date dividers in the note browser.

**Architecture:** The app-level border is rendered once in `app.rs` before each screen's `render()` call; screens no longer fill their own background. The `Screen` trait gets a `border_title()` default that returns the JERNUL pill text; `MainMenu` overrides it to `None`. Category colors are a new lookup function in `theme.rs` applied at render time only.

**Tech Stack:** Rust, ratatui 0.29, crossterm 0.28

---

## File Map

| File | Change |
|------|--------|
| `src/theme.rs` | Add TEAL/SKY/PINK/MAROON constants + `category_color()` |
| `src/screen.rs` | Add `border_title()` to `Screen` trait |
| `src/app.rs` | Render full-window border before each screen |
| `src/screens/main_menu.rs` | Full redesign: sections, ■ indicator, remove "last note", override `border_title()` |
| `src/screens/category_picker.rs` | Remove bg fill, ■ indicator, category colors |
| `src/screens/note_browser.rs` | Remove bg fill, ■ indicator, category color on header, date dividers |
| `src/screens/stats.rs` | Remove bg fill, category colors on labels |
| `src/screens/mood_prompt.rs` | Remove bg fill only |
| `src/screens/name_prompt.rs` | Remove bg fill only |
| `src/screens/dream_questions.rs` | Remove bg fill only |
| `src/screens/writing_habits.rs` | Remove bg fill only |
| `src/screens/dream_stats.rs` | Remove bg fill only |
| `src/screens/mood_stats.rs` | Remove bg fill only |
| `src/screens/word_freq.rs` | Remove bg fill only |
| `src/screens/data.rs` | Remove bg fill only |

---

## Task 1: Add category color constants and lookup to theme.rs

**Files:**
- Modify: `src/theme.rs`

- [ ] **Step 1: Write the failing test**

Add at the bottom of `src/theme.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn category_color_maps_each_category() {
        assert_eq!(category_color("monitoring"), Style::default().fg(TEAL));
        assert_eq!(category_color("lists"),      Style::default().fg(SKY));
        assert_eq!(category_color("dreams"),     Style::default().fg(LAVENDER));
        assert_eq!(category_color("freeform"),   Style::default().fg(PINK));
        assert_eq!(category_color("critical"),   Style::default().fg(MAROON));
        assert_eq!(category_color("unknown"),    Style::default().fg(TEXT));
    }
}
```

- [ ] **Step 2: Run test — verify it fails**

```bash
cargo test category_color 2>&1
```

Expected: compile error — `category_color`, `TEAL`, `SKY`, `PINK`, `MAROON` not found.

- [ ] **Step 3: Add constants and function**

Append to `src/theme.rs` after the existing constants (before any existing test block):

```rust
pub const TEAL:   Color = Color::Rgb(148, 226, 213);
pub const SKY:    Color = Color::Rgb(137, 220, 235);
pub const PINK:   Color = Color::Rgb(245, 194, 231);
pub const MAROON: Color = Color::Rgb(235, 160, 172);

pub fn category_color(name: &str) -> Style {
    let color = match name {
        "monitoring" => TEAL,
        "lists"      => SKY,
        "dreams"     => LAVENDER,
        "freeform"   => PINK,
        "critical"   => MAROON,
        _            => TEXT,
    };
    Style::default().fg(color)
}
```

- [ ] **Step 4: Run test — verify it passes**

```bash
cargo test category_color 2>&1
```

Expected: `test theme::tests::category_color_maps_each_category ... ok`

- [ ] **Step 5: Commit**

```bash
git add src/theme.rs
git commit -m "feat: add category color constants and lookup to theme"
```

---

## Task 2: Add border_title() to Screen trait and full-window border to app.rs

**Files:**
- Modify: `src/screen.rs`
- Modify: `src/app.rs`

- [ ] **Step 1: Add `border_title()` to the Screen trait**

Replace the contents of `src/screen.rs` with:

```rust
use std::path::PathBuf;
use crossterm::event::KeyEvent;
use ratatui::Frame;

pub trait Screen {
    fn render(&mut self, frame: &mut Frame);
    fn handle_input(&mut self, key: KeyEvent) -> Action;

    fn border_title(&self) -> Option<&'static str> {
        Some("JERNUL")
    }
}

pub enum AfterNvim {
    Stay,
    PopToRoot,
    Push(Box<dyn Screen>),
}

pub enum Action {
    None,
    Push(Box<dyn Screen>),
    Pop,
    PopToRoot,
    OpenNvim {
        path: PathBuf,
        read_only: bool,
        jump_to_end: bool,
        after: AfterNvim,
    },
    Quit,
}
```

- [ ] **Step 2: Update app.rs to render the border before each screen**

Replace the `use ratatui` import and the `event_loop` draw call in `src/app.rs`.

Change the imports at the top:

```rust
use ratatui::{
    backend::CrosstermBackend,
    style::Style,
    text::Span,
    widgets::{Block, BorderType, Borders},
    Terminal,
};
```

Change the draw call inside `event_loop` (the block starting with `let screen = self.screens.last_mut()`):

```rust
{
    let screen = self.screens.last_mut().expect("screen stack empty");
    terminal.draw(|frame| {
        let area = frame.area();
        let title = screen.border_title();
        let mut block = Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(theme::LAVENDER))
            .style(theme::base_block());
        if let Some(t) = title {
            block = block.title(Span::styled(
                format!(" {} ", t),
                Style::default().fg(theme::BASE).bg(theme::LAVENDER),
            ));
        }
        frame.render_widget(block, area);
        screen.render(frame);
    })?;
}
```

- [ ] **Step 3: Build — verify it compiles**

```bash
cargo build 2>&1
```

Expected: `Finished`. The border renders but screens still fill their own background (overwriting it for now — fixed in Task 3).

- [ ] **Step 4: Commit**

```bash
git add src/screen.rs src/app.rs
git commit -m "feat: add full-window lavender border rendered at app level"
```

---

## Task 3: Remove background fills from all screens

Every screen currently calls `frame.render_widget(Block::default().style(theme::base_block()), area)` at the top of `render()`. The app-level border in Task 2 now handles the background fill, so these lines must be removed or the border will be overwritten.

**Files:**
- Modify: `src/screens/mood_prompt.rs` (line 75)
- Modify: `src/screens/name_prompt.rs` (line 43)
- Modify: `src/screens/category_picker.rs` (line 25)
- Modify: `src/screens/dream_questions.rs` (line 96)
- Modify: `src/screens/writing_habits.rs` (line 44)
- Modify: `src/screens/dream_stats.rs` (line 24)
- Modify: `src/screens/data.rs` (line 105)
- Modify: `src/screens/stats.rs` (line 57)
- Modify: `src/screens/mood_stats.rs` (line 54)
- Modify: `src/screens/word_freq.rs` (line 24)
- Modify: `src/screens/note_browser.rs` (line 78)
- Modify: `src/screens/main_menu.rs` (line 61)

- [ ] **Step 1: Remove the fill line from each file**

In each file listed above, delete exactly this line:

```rust
        frame.render_widget(Block::default().style(theme::base_block()), area);
```

The surrounding context in every file looks like:

```rust
    fn render(&mut self, frame: &mut Frame) {
        let area = frame.area();
        frame.render_widget(Block::default().style(theme::base_block()), area);  // ← delete this
        // ... rest of render
```

- [ ] **Step 2: Build — verify it compiles**

```bash
cargo build 2>&1
```

Expected: `Finished`. Run `cargo run` and confirm the lavender rounded border is now visible around the entire terminal on every screen, with JERNUL in the top border on all screens except the main menu.

- [ ] **Step 3: Commit**

```bash
git add src/screens/mood_prompt.rs src/screens/name_prompt.rs \
        src/screens/category_picker.rs src/screens/dream_questions.rs \
        src/screens/writing_habits.rs src/screens/dream_stats.rs \
        src/screens/data.rs src/screens/stats.rs src/screens/mood_stats.rs \
        src/screens/word_freq.rs src/screens/note_browser.rs \
        src/screens/main_menu.rs
git commit -m "refactor: remove per-screen background fills (app border handles bg)"
```

---

## Task 4: Redesign main menu

**Files:**
- Modify: `src/screens/main_menu.rs`

- [ ] **Step 1: Replace the full contents of `src/screens/main_menu.rs`**

```rust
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

        // 14 content lines + 1 bottom border = 15
        let menu_height: u16 = 15;

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(menu_height),
                Constraint::Length(preview_rows),
                Constraint::Fill(1),
            ])
            .split(area);

        let make_divider = |label: &str| -> Line {
            let fill = pw.saturating_sub(label.len() + 4);
            Line::from(Span::styled(
                format!("── {} {}", label, "─".repeat(fill)),
                theme::dimmed(),
            ))
        };
        let separator = Line::from(Span::styled("─".repeat(pw), theme::dimmed()));

        let mut lines: Vec<Line> = vec![
            Line::from(Span::styled("J E R N U L", theme::selected())),
            Line::from(Span::styled(
                format!("{} notes · {} words",
                    note_stats.total_entries,
                    stats::format_number(note_stats.total_words),
                ),
                theme::dimmed(),
            )),
            Line::from(""),
            make_divider("JOURNAL"),
        ];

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

        lines.push(separator);
        lines.push(Line::from(vec![
            Span::styled("   quit", theme::dimmed()),
            Span::styled("               esc", theme::dimmed()),
        ]));
        lines.push(Line::from(Span::styled(
            "j/k · enter · or press shortcut key",
            theme::dimmed(),
        )));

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
                let all_items = JOURNAL_ITEMS.iter().chain(TOOL_ITEMS.iter());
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
```

- [ ] **Step 2: Build and run — verify the main menu looks correct**

```bash
cargo build 2>&1
```

Expected: `Finished`. Run `cargo run` and confirm:
- No border title on main menu (just the bare lavender border)
- JOURNAL and TOOLS sections with `── SECTION ──` dividers
- ■ appears in green next to the selected item
- j/k navigation works across all 5 items
- Shortcut keys q/n/v/s/d work
- "last note" is gone

- [ ] **Step 3: Commit**

```bash
git add src/screens/main_menu.rs
git commit -m "feat: redesign main menu with sections, ■ indicator, remove last note"
```

---

## Task 5: Category colors in category picker

**Files:**
- Modify: `src/screens/category_picker.rs`

- [ ] **Step 1: Update the category render loop**

In `src/screens/category_picker.rs`, find the `for (i, cat) in CATEGORY_NAMES.iter().enumerate()` loop inside `render()` and replace it:

Current:
```rust
        for (i, cat) in CATEGORY_NAMES.iter().enumerate() {
            let is_sel = i == self.selected;
            let style = if is_sel { theme::selected() } else { theme::normal() };
            let arrow = if is_sel { "→  " } else { "   " };
            let pad = " ".repeat(16_usize.saturating_sub(cat.len()));
            lines.push(Line::from(vec![
                Span::styled(arrow, style),
                Span::styled(*cat, style),
                Span::styled(format!("{}{}", pad, counts[i]), theme::dimmed()),
            ]));
        }
```

Replace with:
```rust
        for (i, cat) in CATEGORY_NAMES.iter().enumerate() {
            let is_sel = i == self.selected;
            let indicator = if is_sel {
                Span::styled("■  ", Style::default().fg(theme::GREEN))
            } else {
                Span::styled("   ", theme::normal())
            };
            let pad = " ".repeat(16_usize.saturating_sub(cat.len()));
            lines.push(Line::from(vec![
                indicator,
                Span::styled(*cat, theme::category_color(cat)),
                Span::styled(format!("{}{}", pad, counts[i]), theme::dimmed()),
            ]));
        }
```

- [ ] **Step 2: Build and verify**

```bash
cargo build 2>&1
```

Expected: `Finished`. Run `cargo run`, open "new note", and confirm each category name appears in its color with the ■ indicator on the selected row.

- [ ] **Step 3: Commit**

```bash
git add src/screens/category_picker.rs
git commit -m "feat: category colors and ■ indicator in category picker"
```

---

## Task 6: Category colors and date dividers in note browser

**Files:**
- Modify: `src/screens/note_browser.rs`

- [ ] **Step 1: Update the category list view**

In `src/screens/note_browser.rs`, find the category-level render loop (inside the `if matches!(self.level, Level::Categories)` block) and replace it:

Current:
```rust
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
```

Replace with:
```rust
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
```

- [ ] **Step 2: Update the note list header to use category color**

Find this block (inside the notes-level render, after `let (category, all_notes) = ...`):

```rust
        let mut ls = vec![
            Line::from(vec![Span::styled(
                format!("VIEW NOTES · {}", category.to_uppercase()),
                theme::selected(),
            )]),
            Line::from(""),
        ];
```

Replace with:
```rust
        let mut ls = vec![
            Line::from(vec![
                Span::styled("VIEW NOTES · ", theme::dimmed()),
                Span::styled(category.to_uppercase(), theme::category_color(&category)),
            ]),
            Line::from(""),
        ];
```

- [ ] **Step 3: Add date dividers to the note list render loop**

Find the note list render loop (inside the `} else {` block after the `visible.is_empty()` check):

Current:
```rust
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
```

Replace with:
```rust
        } else {
            let end = (self.scroll_offset + list_height).min(count);
            let div_width = inner.width as usize;
            let mut last_date = String::new();
            for (i, path) in visible.iter().enumerate().skip(self.scroll_offset).take(end.saturating_sub(self.scroll_offset)) {
                let date = path.file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_string();
                if date != last_date {
                    let fill = div_width.saturating_sub(date.len() + 4);
                    ls.push(Line::from(Span::styled(
                        format!("── {} {}", date, "─".repeat(fill)),
                        theme::dimmed(),
                    )));
                    last_date = date;
                }
                let is_sel = i == sel;
                let style = if is_sel { theme::selected() } else { theme::normal() };
                let indicator = if is_sel { "→  " } else { "   " };
                let name = Self::note_display_name(path, &category);
                ls.push(Line::from(vec![
                    Span::styled(indicator, style),
                    Span::styled(name, style),
                ]));
            }
        }
```

- [ ] **Step 4: Build and verify**

```bash
cargo build 2>&1
```

Expected: `Finished`. Run `cargo run`, open "view notes", confirm:
- Category list shows each category in its color with ■ indicator
- Drilling into a category shows colored header (e.g. `VIEW NOTES · MONITORING` in teal)
- Note list is grouped by date with `── YYYY-MM-DD ──` dividers between groups

- [ ] **Step 5: Commit**

```bash
git add src/screens/note_browser.rs
git commit -m "feat: category colors and date dividers in note browser"
```

---

## Task 7: Category colors in stats screen

**Files:**
- Modify: `src/screens/stats.rs`

- [ ] **Step 1: Update the entries breakdown line**

In `src/screens/stats.rs`, find the entries breakdown `Line::from(vec![...])` that lists all five category names (around line 107). It currently uses `theme::dimmed()` for each category label.

Current:
```rust
            Line::from(vec![
                Span::styled("entries  ", theme::dimmed()),
                Span::styled("monitoring ", theme::dimmed()),
                Span::styled(counts[0].to_string(), theme::normal()),
                Span::styled("  lists ", theme::dimmed()),
                Span::styled(counts[1].to_string(), theme::normal()),
                Span::styled("  dreams ", theme::dimmed()),
                Span::styled(counts[2].to_string(), theme::normal()),
                Span::styled("  freeform ", theme::dimmed()),
                Span::styled(counts[3].to_string(), theme::normal()),
                Span::styled("  critical ", theme::dimmed()),
                Span::styled(counts[4].to_string(), theme::normal()),
            ]),
```

Replace with:
```rust
            Line::from(vec![
                Span::styled("entries  ", theme::dimmed()),
                Span::styled("monitoring ", theme::category_color("monitoring")),
                Span::styled(counts[0].to_string(), theme::normal()),
                Span::styled("  lists ", theme::category_color("lists")),
                Span::styled(counts[1].to_string(), theme::normal()),
                Span::styled("  dreams ", theme::category_color("dreams")),
                Span::styled(counts[2].to_string(), theme::normal()),
                Span::styled("  freeform ", theme::category_color("freeform")),
                Span::styled(counts[3].to_string(), theme::normal()),
                Span::styled("  critical ", theme::category_color("critical")),
                Span::styled(counts[4].to_string(), theme::normal()),
            ]),
```

- [ ] **Step 2: Build and verify**

```bash
cargo build 2>&1
```

Expected: `Finished`. Run `cargo run`, open stats, and confirm each category name in the entries row appears in its color (teal, sky, lavender, pink, maroon).

- [ ] **Step 3: Commit**

```bash
git add src/screens/stats.rs
git commit -m "feat: category colors in stats screen"
```

---

## Self-Review Checklist

- [x] **Spec coverage:** Theme (Task 1) ✓, app border + JERNUL pill (Task 2) ✓, background fills removed (Task 3) ✓, main menu redesign (Task 4) ✓, category picker colors (Task 5) ✓, note browser colors + dividers (Task 6) ✓, stats colors (Task 7) ✓
- [x] **Placeholders:** None — all steps contain complete code
- [x] **Type consistency:** `border_title() -> Option<&'static str>` used consistently in screen.rs, app.rs, and main_menu.rs. `theme::category_color(name: &str) -> Style` used identically in Tasks 5, 6, 7. `TOTAL_ITEMS` defined and used only in main_menu.rs.
- [x] **`make_divider` closure:** Defined inside `render()` in main_menu.rs — closures can capture `pw` from the enclosing scope. Valid Rust.
