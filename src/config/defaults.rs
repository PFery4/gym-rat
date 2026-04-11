pub mod event {
    /// The frequency at which tick events are emitted.
    pub const TICK_FPS: f64 = 30.0;
}
pub mod scheduler {
    use tokio::time::Duration;

    pub const INITIAL_DELAY: Duration = Duration::from_secs(5);
    pub const DEFAULT_SCHEDULE: &str = "
    [schedule]
    initial_delay = true
    sets = [
    {Warmup = 180},
    [
        8,
        {WORK = 20},
        {Rest = 10},
    ],
    {CoolDown = 180},
    ]
    ";
}
pub mod sounds {
    use tokio::time::Duration;

    pub const FREQUENCY: f32 = 800.;
    pub const AMPLIFICATION: f32 = 0.25;
    pub const DURATION: Duration = Duration::from_millis(750);
}
pub mod timer {
    use tokio::time::Duration;

    pub const FF_RB_DURATION: Duration = Duration::from_secs(3);
}
