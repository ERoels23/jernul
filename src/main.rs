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
use screens::main_menu::MainMenu;

fn main() -> anyhow::Result<()> {
    let config = Config::load()?;
    App::new(config.clone(), Box::new(MainMenu::new(config))).run()
}
