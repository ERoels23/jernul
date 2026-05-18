# Jernul Appearance Overhaul — Design Spec

**Date:** 2026-05-18  
**Status:** Approved

## Overview

A visual redesign of the Jernul TUI covering the full-window border, JERNUL header treatment, main menu restructure, category color system, and note browser date dividers. The Catppuccin Mocha Lavender palette is already in use; this spec extends it.

---

## Section 1: Theme System

Add four new color constants to `src/theme.rs`:

```rust
pub const TEAL:   Color = Color::Rgb(148, 226, 213);  // monitoring
pub const SKY:    Color = Color::Rgb(137, 220, 235);  // lists
pub const PINK:   Color = Color::Rgb(245, 194, 231);  // freeform
pub const MAROON: Color = Color::Rgb(235, 160, 172);  // critical
// LAVENDER already exists — reused for dreams
```

Category mapping: monitoring→TEAL, lists→SKY, dreams→LAVENDER, freeform→PINK, critical→MAROON.

Add a category color lookup function:

```rust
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

No changes to `stats.rs` data structures or `CATEGORY_NAMES`.

---

## Section 2: App-Level Border

The `Screen` trait (`src/screen.rs`) gains one new method with a default:

```rust
fn border_title(&self) -> Option<&str> {
    Some("JERNUL")
}
```

`MainMenu` overrides this to return `None`.

The draw call in `src/app.rs` is updated to render the border before each screen:

```rust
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
```

The title pill (`" JERNUL "`) uses `fg(BASE).bg(LAVENDER)` — dark text on lavender, consistent with the mlbt pattern.

Every screen's existing `frame.render_widget(Block::default().style(theme::base_block()), area)` background fill line is removed — the app-level block handles this.

Affected screens: `category_picker`, `note_browser`, `stats`, `mood_prompt`, `name_prompt`, `dream_questions`, `dream_stats`, `mood_stats`, `word_freq`, `writing_habits`, `data`.

---

## Section 3: Main Menu Redesign

### Items

`ITEMS` is replaced by two separate constants. "last note" is removed entirely (accessible as a CLI argument only).

```rust
const JOURNAL_ITEMS: &[(&str, char)] = &[
    ("quick monitoring", 'q'),
    ("new note",         'n'),
    ("view notes",       'v'),
];

const TOOL_ITEMS: &[(&str, char)] = &[
    ("stats", 's'),
    ("data",  'd'),
];
```

Total selectable items: 5 (indices 0–4).

### Layout

```
J E R N U L
43 notes · 21,847 words

── JOURNAL ──────────────────────
■  quick monitoring           q
   new note                   n
   view notes                 v

── TOOLS ────────────────────────
   stats                      s
   data                       d
─────────────────────────────────
   quit                     esc
j/k · enter · or shortcut key
```

- `■` (green, `theme::GREEN`) replaces `→` as the selection indicator. Non-selected rows have no indicator glyph.
- Section headers are dimmed, full-width, `── LABEL ──...` padded to the paragraph width.
- The bottom separator and quit/hint lines are unchanged except the arrow is removed.

### activate() mapping

| index | action |
|-------|--------|
| 0 | monitoring_action |
| 1 | push CategoryPicker |
| 2 | push NoteBrowser |
| 3 | push StatsScreen |
| 4 | push DataScreen |

---

## Section 4: Sub-Screen JERNUL Pill

Handled entirely by the `border_title()` default on the `Screen` trait (Section 2). No per-screen render changes required beyond removing the background fill line.

The pill appears at the top-left of the border: `╭─ JERNUL ────────...╮`

---

## Section 5: Category Colors

`theme::category_color(name)` is called wherever a category name is rendered as a `Span`. No data logic changes.

**Category picker (`src/screens/category_picker.rs`):**
- Each category name uses `category_color(cat)` for both selected and unselected states.
- The ■ indicator stays `theme::GREEN` on the selected row regardless of category.

**Note browser (`src/screens/note_browser.rs`):**
- The category header line when drilling into a category uses `category_color(category)`.
- Individual note filenames remain `theme::normal()`.

**Stats screen (`src/screens/stats.rs`):**
- Category name labels in the breakdown view use `category_color(name)`.

---

## Section 6: Date Dividers in Note Browser

When displaying the note list within a category, notes are grouped by date with a dimmed divider row inserted between groups:

```
── 2026-05-18 ───────────────────
   morning-checkin
   afternoon-reflection

── 2026-05-17 ───────────────────
   evening-notes
```

- Date is extracted from the filename stem — jernul note filenames are `YYYY-MM-DD.md`, so `path.file_stem()` gives the date string directly.
- Divider rows are visual-only — they are not selectable and not counted in the selection index.
- When the filter is active, dividers for groups with no matching notes are suppressed.

---

## Out of Scope

- Cloud sync
- Dynamic category creation
- Changes to note content, data structures, or file format
