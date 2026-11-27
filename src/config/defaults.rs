use tokio::time::Duration;

pub mod colour {
    pub const BORDER: &str = "#FFFFFF";
    pub const HEADER: &str = "#FFFFFF";
    pub const PREFIX: &str = "#FFFFFF";
    pub const TEXT: &str = "#FFFFFF";
    pub const CLOCK: &str = "#FFFFFF";
    pub const BACKGROUND: &str = "#000000";
}

pub mod event {
    /// The frequency at which tick events are emitted.
    pub const TICK_FPS: f64 = 30.0;
}
pub mod session {
    use super::Duration;

    pub const INITIAL_DELAY: Duration = Duration::from_secs(5);
}
pub mod sounds {
    use super::Duration;

    pub const FREQUENCY: f32 = 800.;
    pub const AMPLIFICATION: f32 = 0.25;
    pub const DURATION: Duration = Duration::from_millis(750);
}
pub mod timer {
    use super::Duration;

    pub const FF_RB_DURATION: Duration = Duration::from_secs(3);
}
