use tokio::time::Duration;

pub trait TimePeriod {
    fn get_total_duration(&self) -> Duration;
}
