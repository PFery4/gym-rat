use serde::Deserialize;

use crate::serde::deserialize_color_from_str;

mod defaults {
    pub const BORDER: &str = "#FFFFFF";
    pub const HEADER: &str = "#FFFFFF";
    pub const PREFIX: &str = "#FFFFFF";
    pub const TEXT: &str = "#FFFFFF";
    pub const CLOCK: &str = "#FFFFFF";
    pub const BACKGROUND: &str = "#000000";
}

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct ColourConfig {
    #[serde(deserialize_with = "deserialize_color_from_str")]
    pub border: String,
    #[serde(deserialize_with = "deserialize_color_from_str")]
    pub header: String,
    #[serde(deserialize_with = "deserialize_color_from_str")]
    pub prefix: String,
    #[serde(deserialize_with = "deserialize_color_from_str")]
    pub text: String,
    #[serde(deserialize_with = "deserialize_color_from_str")]
    pub clock: String,
    #[serde(deserialize_with = "deserialize_color_from_str")]
    pub background: String,
}

impl Default for ColourConfig {
    fn default() -> Self {
        Self {
            border: defaults::BORDER.to_string(),
            header: defaults::HEADER.to_string(),
            prefix: defaults::PREFIX.to_string(),
            text: defaults::TEXT.to_string(),
            clock: defaults::CLOCK.to_string(),
            background: defaults::BACKGROUND.to_string(),
        }
    }
}

impl From<&ColourConfig> for toml_edit::Table {
    fn from(value: &ColourConfig) -> Self {
        let mut table = toml_edit::Table::new();
        table.insert("border", toml_edit::value(&value.border));
        table.insert("header", toml_edit::value(&value.header));
        table.insert("prefix", toml_edit::value(&value.prefix));
        table.insert("text", toml_edit::value(&value.text));
        table.insert("clock", toml_edit::value(&value.clock));
        table.insert("background", toml_edit::value(&value.background));
        table.decor_mut().set_suffix("\n# Hex color codes");
        table
    }
}
