mod app;
mod categories;
mod config;
mod notes;
mod screen;
mod screens;
mod stats;
mod theme;

use app::App;
use config::Config;
use screens::{
    category_picker::CategoryPicker,
    main_menu::MainMenu,
    note_browser::NoteBrowser,
    stats::StatsScreen,
};

fn main() -> anyhow::Result<()> {
    let config = Config::load()?;
    let args: Vec<String> = std::env::args().skip(1).collect();

    match args.first().map(|s| s.as_str()) {
        Some("q") | Some("quick") => {
            // Run monitoring flow directly — full TUI needed for mood prompts
            let action = categories::monitoring_action(&config);
            let initial: Box<dyn screen::Screen> = match action {
                screen::Action::Push(screen) => screen,
                _ => Box::new(MainMenu::new(config.clone())),
            };
            App::new_quick(config, initial).run()
        }
        Some("last") => {
            // Open last note directly in nvim — no TUI needed
            if let Some(path) = notes::load_last_note() {
                std::process::Command::new(&config.editor)
                    .args(["-c", "normal Go"])
                    .args(["-c", "startinsert"])
                    .arg(&path)
                    .status()?;
            } else {
                eprintln!("No last note found.");
            }
            Ok(())
        }
        Some("new") => {
            App::new(config.clone(), Box::new(CategoryPicker::new(config))).run()
        }
        Some("view") => {
            App::new(config.clone(), Box::new(NoteBrowser::new(config))).run()
        }
        Some("stats") => {
            App::new(config.clone(), Box::new(StatsScreen::new(config))).run()
        }
        _ => {
            // No args (or unrecognised) — full app
            App::new(config.clone(), Box::new(MainMenu::new(config))).run()
        }
    }
}
