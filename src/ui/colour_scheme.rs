use std::str::FromStr;

use color_eyre::eyre;
use ratatui::style::Color;

use crate::config::colour_config::ColourConfig;

#[derive(Clone, Debug)]
pub struct ColourScheme {
    pub border_colour: Color,
    pub header_colour: Color,
    pub prefix_colour: Color,
    pub text_colour: Color,
    pub clock_colour: Color,
    pub background_colour: Color,
}

impl TryFrom<&ColourConfig> for ColourScheme {
    type Error = eyre::Report;

    fn try_from(value: &ColourConfig) -> Result<Self, Self::Error> {
        Ok(Self {
            border_colour: Color::from_str(&value.border)?,
            header_colour: Color::from_str(&value.header)?,
            prefix_colour: Color::from_str(&value.prefix)?,
            text_colour: Color::from_str(&value.text)?,
            clock_colour: Color::from_str(&value.clock)?,
            background_colour: Color::from_str(&value.background)?,
        })
    }
}
