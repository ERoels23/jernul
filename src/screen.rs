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
