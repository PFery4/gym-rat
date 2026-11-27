use serde::Deserialize;

use crate::config::defaults;

#[derive(Clone, Debug, Deserialize)]
pub struct ColourConfig {
    pub border_colour: String,
    pub header_colour: String,
    pub prefix_colour: String,
    pub text_colour: String,
    pub clock_colour: String,
    pub background_colour: String,
}

impl Default for ColourConfig {
    fn default() -> Self {
        Self {
            border_colour: defaults::colour::BORDER.to_string(),
            header_colour: defaults::colour::HEADER.to_string(),
            prefix_colour: defaults::colour::PREFIX.to_string(),
            text_colour: defaults::colour::TEXT.to_string(),
            clock_colour: defaults::colour::CLOCK.to_string(),
            background_colour: defaults::colour::BACKGROUND.to_string(),
        }
    }
}

impl From<&ColourConfig> for toml_edit::Table {
    fn from(value: &ColourConfig) -> Self {
        let mut table = toml_edit::Table::new();
        table.insert("border", toml_edit::value(&value.border_colour));
        table.insert("header", toml_edit::value(&value.header_colour));
        table.insert("prefix", toml_edit::value(&value.prefix_colour));
        table.insert("text", toml_edit::value(&value.text_colour));
        table.insert("clock", toml_edit::value(&value.clock_colour));
        table.insert("background", toml_edit::value(&value.background_colour));
        table
    }
}
