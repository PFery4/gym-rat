use std::str::FromStr;

use ratatui::style::Color;

use crate::config::color_config::ColorThemeConfig;

#[derive(Clone, Debug)]
pub struct ColorScheme {
    pub border: Color,
    pub header: Color,
    pub prefix: Color,
    pub text: Color,
    pub clock: Color,
    pub background: Option<Color>,
}

impl From<&ColorThemeConfig> for ColorScheme {
    fn from(value: &ColorThemeConfig) -> Self {
        let parse_config_field = |color_str| {
            Color::from_str(color_str).expect(
                "ColorThemeConfig field cannot fail \
                    to parse into a Color (conversion success \
                    is checked upon instantiation of ColorThemeConfig)",
            )
        };
        Self {
            border: parse_config_field(&value.border),
            header: parse_config_field(&value.header),
            prefix: parse_config_field(&value.prefix),
            text: parse_config_field(&value.text),
            clock: parse_config_field(&value.clock),
            background: value
                .background
                .as_ref()
                .map(|bkgr| parse_config_field(&bkgr)),
        }
    }
}
