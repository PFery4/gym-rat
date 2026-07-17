use crate::{app::App, config::directories_config::DirectoriesConfig};

pub mod app;
pub mod config;
pub mod event;
pub mod screens;
pub mod session;
pub mod sounds;
pub mod timer;

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    let dir_config = DirectoriesConfig::try_new()?;
    dir_config.create_dirs_if_non_existent()?;
    let app_config = dir_config.try_get_app_config()?;

    color_eyre::install()?;
    let terminal = ratatui::init();
    let result = App::new(app_config, dir_config.get_data_dir())?
        .run(terminal)
        .await;
    ratatui::restore();
    result
}
