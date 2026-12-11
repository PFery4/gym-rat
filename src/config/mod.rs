use color_eyre::eyre;

use crate::config::{
    app_config::AppConfig, colour_config::ColorThemeConfig, directories_config::DirectoriesConfig,
};

pub mod app_config;
pub mod colour_config;
pub mod directories_config;
pub mod sound_config;

#[derive(Debug)]
pub struct Config {
    app_config: AppConfig,
    color_theme_config: ColorThemeConfig,
    dir_config: DirectoriesConfig,
}

impl Config {
    pub fn try_new() -> eyre::Result<Self> {
        let dir_config = DirectoriesConfig::try_new(true)?;
        dir_config.create_config_files_if_non_existent()?;

        let app_config = AppConfig::try_from(dir_config.get_config_dir())?;

        let color_theme_config =
            ColorThemeConfig::try_new(&dir_config, &app_config).unwrap_or_default();

        Ok(Self {
            app_config,
            color_theme_config,
            dir_config,
        })
    }

    pub fn get_app_config(&self) -> &AppConfig {
        &self.app_config
    }

    pub fn get_color_theme_config(&self) -> &ColorThemeConfig {
        &self.color_theme_config
    }

    pub fn get_dir_config(&self) -> &DirectoriesConfig {
        &self.dir_config
    }
}
