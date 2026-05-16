use crate::{config::Config, screen::{Action, Screen}, theme};
use crossterm::event::KeyEvent;
use ratatui::{widgets::Block, Frame};

pub struct ListTypePicker;
impl ListTypePicker {
    pub fn new(_name: String, _config: Config) -> Self { Self }
}
impl Screen for ListTypePicker {
    fn render(&mut self, frame: &mut Frame) {
        frame.render_widget(Block::default().style(theme::base_block()), frame.area());
    }
    fn handle_input(&mut self, _key: KeyEvent) -> Action { Action::None }
}
