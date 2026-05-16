# Jernul Design Spec
_2026-05-16_

## Overview

Jernul is a personal journaling CLI program written in Rust with a Ratatui TUI. It handles all file management and note setup, delegating text editing to nvim. The command is `jer` (alias `jernul`).

---

## Visual Design

- **Style:** Minimal/zen — no logo, pure list navigation. Keyboard-first, vim-like feel.
- **Color scheme:** Catppuccin Mocha with Lavender accent throughout.
  - Base: `#1e1e2e` | Text: `#cdd6f4` | Accent/selected: `#b4befe` (Lavender)
  - Dimmed/hints: `#6c7086` | Borders: `#313244`
  - Green `#a6e3a1` for positive actions/good mood, Red `#f38ba8` for errors/low mood
- **Navigation:** j/k or arrow keys to move, Enter to select, Esc to go back (always pops screen stack), number/letter shortcuts for speed.

---

## Configuration

**File:** `~/.config/jernul/config.toml`  
Created with defaults on first run if missing.

```toml
notes_dir = "~/Documents/jernul"
editor = "nvim"
```

---

## Storage Structure

```
~/Documents/jernul/          ← default, configurable
  monitoring/
    2026-05-16.md            ← one file per day, entries appended
    2026-05-15.md
  lists/
    movies-to-watch.md
    2026-05-16-14-30.md      ← fallback name when user skips naming
  dreams/
    2026-05-16.md
  freeform/
    shower-thoughts.md
    2026-05-16-09-15.md

~/.local/share/jernul/last   ← path of most recently opened note
~/.config/jernul/config.toml
```

**Monitoring daily file format:**
```markdown
# 2026-05-16

## 09:15
**Mood before:** 7
**Mood after:** 8

---

## 14:30
**Mood before:** feeling anxious
**Mood after:** 6

---
```
Each `jer q` appends a new `## HH:MM` block to today's file. The `---` separator is written after post-mood is recorded.

**Note naming rules:**
| Category   | Naming                                      |
|------------|---------------------------------------------|
| Monitoring | `YYYY-MM-DD.md` (one per day, appended)     |
| Dreams     | `YYYY-MM-DD.md`                             |
| Lists      | User-provided name; fallback `YYYY-MM-DD-HH-MM.md` |
| Freeform   | User-provided name; fallback `YYYY-MM-DD-HH-MM.md` |

---

## CLI Entry Points

| Command              | Behavior                                              |
|----------------------|-------------------------------------------------------|
| `jer` / `jernul`     | Full TUI, opens at MainMenu                           |
| `jer q` / `jer quick`| Skip TUI, go straight to monitoring pre-flight        |
| `jer last`           | Open last accessed note in nvim directly              |
| `jer new`            | Open TUI at CategoryPicker                            |
| `jer view`           | Open TUI at NoteBrowser                               |
| `jer stats`          | Open TUI at StatsScreen                               |

---

## Architecture

### Screen trait

```rust
pub trait Screen {
    fn render(&self, frame: &mut Frame);
    fn handle_input(&mut self, key: KeyEvent) -> Action;
}

pub enum Action {
    None,
    Push(Box<dyn Screen>),
    Pop,
    PopToRoot,           // used after completing a note flow — auto-returns to MainMenu
    OpenNvim { path: PathBuf, read_only: bool },
    Quit,
}
```

### App loop (`app.rs`)

Holds `Vec<Box<dyn Screen>>`. Each tick: render the top screen, read a key event, call `handle_input()`, act on returned `Action`. `Esc` always pops — except at the root (MainMenu), where an empty stack maps Esc to `Quit`. After completing a full note-creation flow, the final screen returns `PopToRoot` so the user is returned to MainMenu automatically without pressing Esc multiple times.

### Module layout

```
src/
  main.rs              ← CLI arg parsing, launch app or short-circuit
  app.rs               ← App struct, main event loop, screen stack
  screen.rs            ← Screen trait + Action enum
  config.rs            ← load/save ~/.config/jernul/config.toml
  theme.rs             ← Catppuccin Mocha Lavender color constants
  notes.rs             ← file creation, listing, appending, word counting
  screens/
    main_menu.rs
    category_picker.rs
    name_prompt.rs
    mood_prompt.rs
    note_browser.rs    ← category → note list → open (read-only)
    stats.rs
  categories/
    mod.rs             ← Category enum + pre-flight dispatch
    monitoring.rs
    lists.rs
    dreams.rs
    freeform.rs
```

---

## Screen Navigation Flow

```
MainMenu
  ├─[n] CategoryPicker
  │       ├─ monitoring → MoodPrompt(pre) → nvim → MoodPrompt(post) → pop×3
  │       ├─ lists      → NamePrompt → ListTypePicker → nvim → pop×4
  │       ├─ dreams     → DreamQuestions → nvim → pop×3
  │       └─ freeform   → NamePrompt → nvim → pop×3
  ├─[q] monitoring pre-flight (same as above, bypasses CategoryPicker)
  ├─[v] NoteBrowser(categories) → NoteBrowser(notes) → nvim(read-only) → pop×2
  ├─[s] StatsScreen
  ├─[l] read last file → nvim directly
  └─[esc] Quit
```

---

## Screen Behaviors

### MainMenu
Options with letter shortcuts shown inline. j/k or letter to select, Enter to confirm.
```
J E R N U L
→  quick note          q
   new note            n
   view notes          v
   stats               s
   last note           l
   quit               esc
```

### MoodPrompt
Single-line input. Accepts `1`–`10` or free text. Enter with no input writes `N/A`. A `label` field distinguishes pre vs. post ("Mood before:" / "Mood after:").

### NamePrompt
Single-line input for note title. Enter with no text falls back to `YYYY-MM-DD-HH-MM` filename. Shown for Lists and Freeform categories.

### ListTypePicker
Two-option screen: `checklist` (seeds file with one `- [ ] ` line) or `regular` (seeds file with one `- ` line). nvim opens with the cursor at end of that line, ready to type.

### DreamQuestions
A sequence of short prompts that populate a note header before nvim opens. Exact questions TBD.

### NoteBrowser
- First level: category list (j/k, Enter)
- Second level: note list for selected category (j/k, Enter, `/` to fuzzy filter by filename)
- Opens selected note with `nvim -R` (read-only)
- Esc at any level pops back

### StatsScreen
- Mood bar chart (last 7 days by default, toggle 7/14/30 with `t`)
- Total entries, total words, average entry length, average mood score
- Stats computed on-the-fly by walking the notes directory — no database

---

## External Process Integration

Jernul spawns nvim as a child process and **waits for it to exit** before continuing. After nvim exits, any pending post-flight steps run (e.g., MoodPrompt post). The path of the opened note is always written to `~/.local/share/jernul/last`.

```rust
std::process::Command::new(&config.editor)
    .arg(&note_path)
    .status()
    .expect("failed to launch editor");
```

For read-only view: `.arg("-R")` is prepended.

---

## Out of Scope (for now)

- Cloud sync / remote hosting
- Encryption
- Mobile access
- Auto markdown rendering inside nvim (nice-to-have, user-managed plugin)
- Dream question details (exact prompts TBD during implementation)
