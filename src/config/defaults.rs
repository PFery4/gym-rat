use tokio::time::Duration;

pub mod event {
    /// The frequency at which tick events are emitted.
    pub const TICK_FPS: f64 = 30.0;
}
pub mod session {
    use super::*;

    pub const INITIAL_DELAY: Duration = Duration::from_secs(5);
    pub const DEFAULT_SESSION_FILE_NAME: &str = "default_session.toml";
    pub const DEFAULT_SESSION_TOML_FILE: &str =
        include_str!("../../data/session/default_session.toml");
}
pub mod sounds {
    use super::*;

    pub const FREQUENCY: f32 = 800.;
    pub const AMPLIFICATION: f32 = 0.25;
    pub const DURATION: Duration = Duration::from_millis(750);
}
pub mod timer {
    use super::*;

    pub const FF_RB_DURATION: Duration = Duration::from_secs(3);
}
