use std::{fs, path::Path, str::FromStr};

use color_eyre::eyre::{self, eyre};
use ratatui::style::Color;
use serde::Deserialize;

use crate::config::{app_config::AppConfig, directories_config::DirectoriesConfig};

mod defaults {
    pub const BORDER: &str = "#FFFFFF";
    pub const HEADER: &str = "#FFFFFF";
    pub const PREFIX: &str = "#FFFFFF";
    pub const TEXT: &str = "#FFFFFF";
    pub const CLOCK: &str = "#FFFFFF";
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct ColorThemeConfig {
    pub border: String,
    pub header: String,
    pub prefix: String,
    pub text: String,
    pub clock: String,
    pub background: Option<String>,
}

impl ColorThemeConfig {
    pub fn get_theme_filepath(
        dir_config: &DirectoriesConfig,
        app_config: &AppConfig,
    ) -> Option<std::path::PathBuf> {
        dir_config
            .get_themes_dir()
            .and_then(|themes_dir| {
                app_config
                    .theme
                    .as_ref()
                    .map(|theme| themes_dir.join(format!("{theme}.toml")))
            })
            .filter(|dir_path| dir_path.exists() && dir_path.is_file())
    }

    pub fn try_new(dir_config: &DirectoriesConfig, app_config: &AppConfig) -> eyre::Result<Self> {
        Self::get_theme_filepath(dir_config, app_config)
            .ok_or(eyre!(
                "Error: theme file not found.\n\n{:?}\n\n{:?}",
                dir_config,
                app_config
            ))
            .and_then(|valid_file_path| Self::try_from(valid_file_path.as_path()))
    }
}

impl Default for ColorThemeConfig {
    fn default() -> Self {
        Self {
            border: defaults::BORDER.to_string(),
            header: defaults::HEADER.to_string(),
            prefix: defaults::PREFIX.to_string(),
            text: defaults::TEXT.to_string(),
            clock: defaults::CLOCK.to_string(),
            background: None,
        }
    }
}

impl TryFrom<&str> for ColorThemeConfig {
    type Error = eyre::Report;

    fn try_from(toml_string: &str) -> Result<Self, Self::Error> {
        let check_value_parses_into_color = |color_str| Color::from_str(color_str);

        let color_theme_config = toml_edit::de::from_str::<ColorThemeConfig>(toml_string)?;

        check_value_parses_into_color(color_theme_config.border.as_str())?;
        check_value_parses_into_color(color_theme_config.header.as_str())?;
        check_value_parses_into_color(color_theme_config.prefix.as_str())?;
        check_value_parses_into_color(color_theme_config.text.as_str())?;
        check_value_parses_into_color(color_theme_config.clock.as_str())?;
        if let Some(bkgr) = &color_theme_config.background {
            check_value_parses_into_color(bkgr)?;
        }

        Ok(color_theme_config)
    }
}

impl TryFrom<&Path> for ColorThemeConfig {
    type Error = eyre::Report;

    fn try_from(file_path: &Path) -> Result<Self, Self::Error> {
        let file_contents = fs::read_to_string(file_path)?;

        Ok(Self::try_from(file_contents.as_str())
            .map_err(|err| eyre!("in theme file:\n{:?}\n\n{}", file_path, err))?)
    }
}

impl From<&ColorThemeConfig> for toml_edit::Table {
    fn from(value: &ColorThemeConfig) -> Self {
        let mut table = toml_edit::Table::new();
        table.insert("border", toml_edit::value(&value.border));
        table.insert("header", toml_edit::value(&value.header));
        table.insert("prefix", toml_edit::value(&value.prefix));
        table.insert("text", toml_edit::value(&value.text));
        table.insert("clock", toml_edit::value(&value.clock));
        if let Some(bkgr) = &value.background {
            table.insert("background", toml_edit::value(bkgr));
        }
        table.decor_mut().set_suffix("\n# Hex color codes");
        table
    }
}
