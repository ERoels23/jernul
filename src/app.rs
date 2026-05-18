use std::io;
use std::path::Path;
use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    style::Style,
    text::Span,
    widgets::{Block, BorderType, Borders},
    Terminal,
};
use crate::{config::Config, notes, screen::{Action, AfterNvim, Screen}, theme};

pub struct App {
    screens: Vec<Box<dyn Screen>>,
    config: Config,
    quit_on_pop_to_root: bool,
}

impl App {
    pub fn new(config: Config, initial_screen: Box<dyn Screen>) -> Self {
        Self { screens: vec![initial_screen], config, quit_on_pop_to_root: false }
    }

    pub fn new_quick(config: Config, initial_screen: Box<dyn Screen>) -> Self {
        Self { screens: vec![initial_screen], config, quit_on_pop_to_root: true }
    }

    pub fn run(mut self) -> Result<()> {
        enable_raw_mode()?;
        execute!(io::stdout(), EnterAlternateScreen)?;
        let backend = CrosstermBackend::new(io::stdout());
        let mut terminal = Terminal::new(backend)?;

        let result = self.event_loop(&mut terminal);

        disable_raw_mode()?;
        execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
        terminal.show_cursor()?;
        result
    }

    fn event_loop(
        &mut self,
        terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    ) -> Result<()> {
        loop {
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

            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                let action = self.screens.last_mut().unwrap().handle_input(key);
                match action {
                    Action::None => {}
                    Action::Push(screen) => self.screens.push(screen),
                    Action::Pop => {
                        if self.screens.len() <= 1 {
                            return Ok(());
                        }
                        self.screens.pop();
                    }
                    Action::PopToRoot => {
                        if self.quit_on_pop_to_root {
                            return Ok(());
                        }
                        self.screens.truncate(1);
                    }
                    Action::OpenNvim { path, read_only, jump_to_end, after } => {
                        open_nvim(&path, read_only, jump_to_end, &self.config)?;
                        terminal.clear()?;
                        notes::save_last_note(&path)?;
                        match after {
                            AfterNvim::Stay => {}
                            AfterNvim::PopToRoot => self.screens.truncate(1),
                            AfterNvim::Push(next) => self.screens.push(next),
                        }
                    }
                    Action::Quit => return Ok(()),
                }
            }
        }
    }
}

pub fn open_nvim(path: &Path, read_only: bool, jump_to_end: bool, config: &Config) -> Result<()> {
    disable_raw_mode()?;
    execute!(io::stdout(), LeaveAlternateScreen)?;

    let mut cmd = std::process::Command::new(&config.editor);
    if read_only {
        cmd.arg("-R");
    } else if jump_to_end {
        cmd.args(["-c", "normal Go"]);
        cmd.args(["-c", "startinsert"]);
    }
    cmd.arg(path);
    let status = cmd.status();

    // Restore TUI state regardless of whether spawn succeeded
    enable_raw_mode()?;
    execute!(io::stdout(), EnterAlternateScreen)?;

    status?;
    Ok(())
}
