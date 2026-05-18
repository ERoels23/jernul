use ratatui::style::{Color, Style};

pub const BASE: Color = Color::Rgb(30, 30, 46);
pub const SURFACE0: Color = Color::Rgb(49, 50, 68);
pub const OVERLAY0: Color = Color::Rgb(108, 112, 134);
pub const TEXT: Color = Color::Rgb(205, 214, 244);
pub const LAVENDER: Color = Color::Rgb(180, 190, 254);
pub const GREEN: Color = Color::Rgb(166, 227, 161);
pub const RED: Color = Color::Rgb(243, 139, 168);
pub const TEAL: Color = Color::Rgb(148, 226, 213);
pub const SKY: Color = Color::Rgb(137, 220, 235);
pub const PINK: Color = Color::Rgb(245, 194, 231);
pub const MAROON: Color = Color::Rgb(235, 160, 172);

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
