use serde::de;
use tokio::time::Duration;

pub fn deserialize_duration_from_secs<'de, D>(deserializer: D) -> Result<Duration, D::Error>
where
    D: de::Deserializer<'de>,
{
    let seconds: u64 = de::Deserialize::deserialize(deserializer)?;
    Ok(Duration::from_secs(seconds))
}
