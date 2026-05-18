use crate::{
    config::Config,
    notes,
    screen::Action,
    screens::{
        dream_questions::DreamQuestions,
        mood_prompt::MoodPrompt,
        name_prompt::NamePrompt,
    },
};

pub fn build_action(category: &str, config: &Config) -> Action {
    match category {
        "monitoring" => monitoring_action(config),
        "lists"      => Action::Push(Box::new(NamePrompt::new("lists", config.clone()))),
        "dreams"     => Action::Push(Box::new(DreamQuestions::new(config.clone()))),
        "freeform"   => Action::Push(Box::new(NamePrompt::new("freeform", config.clone()))),
        "critical"   => Action::Push(Box::new(NamePrompt::new("critical", config.clone()))),
        _            => Action::None,
    }
}

pub fn monitoring_action(config: &Config) -> Action {
    let path = notes::today_monitoring_path(&config.notes_dir);
    // Ensure monitoring dir and day-file exist
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).ok();
    }
    if !path.exists() {
        let header = format!("# {}\n\n", chrono::Local::now().format("%Y-%m-%d"));
        notes::write_file(&path, &header).ok();
    }
    Action::Push(Box::new(MoodPrompt::pre(path, config.clone())))
}
