use crate::{app::App, config::Config};

pub mod app;
pub mod config;
pub mod event;
pub mod screens;
pub mod session;
pub mod sounds;
pub mod timer;

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    let config = Config::try_new()?;

    color_eyre::install()?;
    let terminal = ratatui::init();
    let result = App::try_new(config)?.run(terminal).await;
    ratatui::restore();
    result
}
