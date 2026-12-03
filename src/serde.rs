use serde::de;
use tokio::time::Duration;

pub fn deserialize_duration_from_secs<'de, D>(deserializer: D) -> Result<Duration, D::Error>
where
    D: de::Deserializer<'de>,
{
    Ok(Duration::from_secs(de::Deserialize::deserialize(
        deserializer,
    )?))
}

pub fn deserialize_duration_from_secs_f32<'de, D>(deserializer: D) -> Result<Duration, D::Error>
where
    D: de::Deserializer<'de>,
{
    Ok(Duration::from_secs_f32(de::Deserialize::deserialize(
        deserializer,
    )?))
}
