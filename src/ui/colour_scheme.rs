use std::str::FromStr;

use ratatui::style::Color;

use crate::config::colour_config::ColorThemeConfig;

#[derive(Clone, Debug)]
pub struct ColourScheme {
    pub border_colour: Color,
    pub header_colour: Color,
    pub prefix_colour: Color,
    pub text_colour: Color,
    pub clock_colour: Color,
    pub background_colour: Option<Color>,
}

impl From<&ColorThemeConfig> for ColourScheme {
    fn from(value: &ColorThemeConfig) -> Self {
        let parse_config_field = |color_str| {
            Color::from_str(color_str).expect(
                "ColorThemeConfig field cannot fail \
                    to parse into a Color (conversion success \
                    is checked upon instantiation of ColorThemeConfig)",
            )
        };
        Self {
            border_colour: parse_config_field(&value.border),
            header_colour: parse_config_field(&value.header),
            prefix_colour: parse_config_field(&value.prefix),
            text_colour: parse_config_field(&value.text),
            clock_colour: parse_config_field(&value.clock),
            background_colour: value
                .background
                .as_ref()
                .map(|bkgr| parse_config_field(&bkgr)),
        }
    }
}
