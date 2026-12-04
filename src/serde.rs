use std::str::FromStr;

use ratatui::style::Color;
use serde::{Deserialize, de};
use tokio::time::Duration;

pub fn deserialize_duration_from_secs<'de, D>(deserializer: D) -> Result<Duration, D::Error>
where
    D: de::Deserializer<'de>,
{
    Ok(Duration::from_secs(u64::deserialize(deserializer)?))
}

pub fn deserialize_duration_from_secs_f32<'de, D>(deserializer: D) -> Result<Duration, D::Error>
where
    D: de::Deserializer<'de>,
{
    Ok(Duration::from_secs_f32(f32::deserialize(deserializer)?))
}

pub fn deserialize_color_from_str<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: de::Deserializer<'de>,
{
    let color_str = String::deserialize(deserializer)?;
    let _color = Color::from_str(&color_str).map_err(de::Error::custom)?;
    Ok(color_str)
}
