use crate::app::App;

pub mod app;
pub mod config;
pub mod event;
pub mod parse;
pub mod scheduler;
pub mod screen_events;
pub mod sounds;
pub mod timer;
pub mod ui;

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    config::mkdir_project_config_directory()?;
    color_eyre::install()?;
    let terminal = ratatui::init();
    let result = App::new()?.run(terminal).await;
    ratatui::restore();
    result
}
