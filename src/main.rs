use crate::app::App;

pub mod app;
pub mod event;
pub mod parse;
pub mod scheduler;
pub mod sounds;
pub mod timer;
pub mod ui;

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let terminal = ratatui::init();
    let result = App::new().run(terminal).await;
    ratatui::restore();
    result
}