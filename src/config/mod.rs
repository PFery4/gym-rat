use color_eyre::eyre;

use crate::config::{app_config::AppConfig, directories_config::DirectoriesConfig};

pub mod app_config;
pub mod colour_config;
pub mod directories_config;
pub mod sound_config;

#[derive(Debug)]
pub struct Config {
    app_config: AppConfig,
    dir_config: DirectoriesConfig,
}

impl Config {
    pub fn try_new() -> eyre::Result<Self> {
        let dir_config = DirectoriesConfig::try_new(true)?;
        dir_config.create_config_files_if_non_existent()?;

        let app_config = AppConfig::try_from(dir_config.get_config_dir())?;

        Ok(Self {
            app_config,
            dir_config,
        })
    }

    pub fn get_app_config(&self) -> &AppConfig {
        &self.app_config
    }

    pub fn get_dir_config(&self) -> &DirectoriesConfig {
        &self.dir_config
    }
}
