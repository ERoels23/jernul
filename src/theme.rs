use ratatui::style::{Color, Style};

pub const BASE: Color = Color::Rgb(30, 30, 46);
pub const SURFACE0: Color = Color::Rgb(49, 50, 68);
pub const OVERLAY0: Color = Color::Rgb(108, 112, 134);
pub const TEXT: Color = Color::Rgb(205, 214, 244);
pub const LAVENDER: Color = Color::Rgb(180, 190, 254);
pub const GREEN: Color = Color::Rgb(166, 227, 161);
pub const RED: Color = Color::Rgb(243, 139, 168);

pub fn selected() -> Style {
    Style::default().fg(LAVENDER)
}

pub fn normal() -> Style {
    Style::default().fg(TEXT)
}

pub fn dimmed() -> Style {
    Style::default().fg(OVERLAY0)
}

pub fn base_block() -> Style {
    Style::default().bg(BASE)
}
