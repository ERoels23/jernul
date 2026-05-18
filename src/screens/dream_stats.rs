use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Margin},
    style::Style,
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use crate::{config::Config, screen::{Action, Screen}, stats, theme};

pub struct DreamStatsScreen {
    data: stats::RichStats,
}

impl DreamStatsScreen {
    pub fn new(config: Config) -> Self {
        let data = stats::compute_rich(&config.notes_dir);
        Self { data }
    }
}

impl Screen for DreamStatsScreen {
    fn render(&mut self, frame: &mut Frame) {
        let area = frame.area();

        let data = &self.data;

        let inner_area = area.inner(Margin { horizontal: 1, vertical: 1 });
        let hint_split = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Fill(1), Constraint::Length(1)])
            .split(inner_area);
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(20),
                Constraint::Fill(1),
            ])
            .split(hint_split[0]);

        let mut lines: Vec<Line> = vec![
            Line::from(vec![Span::styled("DREAM STATS", theme::selected())]),
            Line::from(""),
        ];

        // dreams is index 2 in CATEGORY_NAMES
        if data.category_counts[2] == 0 {
            lines.push(Line::from(vec![Span::styled("  no dream notes yet", theme::dimmed())]));
        } else {
            // Topics bar chart
            lines.push(Line::from(vec![Span::styled("topics", theme::dimmed())]));
            let topic_order = ["fun", "scary", "horny", "paralysis", "weird"];
            let max_topic = topic_order.iter()
                .filter_map(|t| data.dream_topics.get(*t))
                .copied()
                .max()
                .unwrap_or(0)
                .max(1);
            for topic in &topic_order {
                let count = data.dream_topics.get(*topic).copied().unwrap_or(0);
                let bar_len = count * 20 / max_topic;
                let bar = "█".repeat(bar_len);
                lines.push(Line::from(vec![
                    Span::styled(format!("  {:10} ", topic), theme::dimmed()),
                    Span::styled(bar, Style::default().fg(theme::LAVENDER)),
                    Span::styled(format!(" {}", count), theme::normal()),
                ]));
            }
            lines.push(Line::from(""));

            // Mood on waking sparkline
            if !data.dream_moods.is_empty() {
                let blocks = ["▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"];
                let spark: String = data.dream_moods.iter()
                    .map(|&s| blocks[((s as usize).saturating_sub(1)).min(7)])
                    .collect::<Vec<_>>()
                    .join("");
                let avg = data.dream_moods.iter().map(|&s| s as f32).sum::<f32>()
                    / data.dream_moods.len() as f32;
                lines.push(Line::from(vec![
                    Span::styled("mood on waking  ", theme::dimmed()),
                    Span::styled(spark, Style::default().fg(theme::LAVENDER)),
                    Span::styled(format!("  avg {:.1}", avg), theme::dimmed()),
                ]));
                lines.push(Line::from(""));
            }

            // Top people
            if !data.dream_people.is_empty() {
                lines.push(Line::from(vec![Span::styled("top people", theme::dimmed())]));
                for (name, count) in data.dream_people.iter().take(5) {
                    lines.push(Line::from(vec![
                        Span::styled(format!("  {}", name), theme::normal()),
                        Span::styled(format!(" ({})", count), theme::dimmed()),
                    ]));
                }
            }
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
        frame.render_widget(
            Paragraph::new(Line::from(Span::styled("esc to go back", theme::dimmed()))),
            hint_split[1].inner(Margin { horizontal: 4, vertical: 0 }),
        );
    }

    fn handle_input(&mut self, key: KeyEvent) -> Action {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => Action::Pop,
            _ => Action::None,
        }
    }
}
