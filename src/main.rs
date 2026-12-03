use crate::{app::App, config::Config};

pub mod app;
pub mod config;
pub mod event;
pub mod screens;
pub mod serde;
pub mod session;
pub mod sounds;
pub mod time;
pub mod ui;

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let config = Config::try_new()?;
    let app = App::try_new(&config)?;
    let terminal = ratatui::init();
    let result = app.run(terminal).await;
    ratatui::restore();
    result
}
