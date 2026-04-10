use directories::{self, ProjectDirs};
use color_eyre::eyre;
use serde::Deserialize;
use std::{fs, path::{Path, PathBuf}};
use tokio::time::Duration;

const ENV_DATA_DIR: &str = "HIIT_TUI_DATA_DIR";
const ENV_CONFIG_DIR: &str = "HIIT_TUI_CONFIG_DIR";
const PROJECT_QUALIFIER: &str = "";
const PROJECT_ORGANIZATION: &str = "";
const APPLICATION_NAME: &str = "hiit-tui-project";
const CONFIG_FILE_NAME: &str = "config.toml";

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub tick_fps: f64,
    pub ff_rb_duration: Duration,
    pub init_delay_duration: Duration,
    pub schedule: String,
    pub sound_config: SoundConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self { 
            tick_fps: defaults::event::TICK_FPS,
            ff_rb_duration: defaults::timer::FF_RB_DURATION,
            init_delay_duration: defaults::scheduler::INITIAL_DELAY,
            schedule: defaults::scheduler::DEFAULT_SCHEDULE.to_string(),
            sound_config: SoundConfig::default(),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct SoundConfig {
    pub frequency: f32,
    pub amplitude: f32,
    pub duration: Duration,
}

impl Default for SoundConfig {
    fn default() -> Self {
        Self { 
            frequency: defaults::sounds::FREQUENCY,
            amplitude: defaults::sounds::AMPLIFICATION,
            duration: defaults::sounds::DURATION,
        }
    }
}

pub mod defaults {
    pub mod event {
        /// The frequency at which tick events are emitted.
        pub const TICK_FPS: f64 = 30.0;
    }
    pub mod scheduler {
        use tokio::time::Duration;

        pub const INITIAL_DELAY: Duration = Duration::from_secs(5);
        pub const DEFAULT_SCHEDULE: &str = "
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
}

pub fn get_data_dir() -> eyre::Result<PathBuf> {
    let directory = if let Ok(s) = std::env::var(ENV_DATA_DIR) {
        PathBuf::from(s)
    } else if let Some(proj_dirs) = ProjectDirs::from(PROJECT_QUALIFIER, PROJECT_ORGANIZATION, APPLICATION_NAME) {
        proj_dirs.data_local_dir().to_path_buf()
    } else {
        return Err(eyre::eyre!("Unable to find data directory for {}", APPLICATION_NAME));
    };
    Ok(directory)
}

pub fn get_config_dir() -> eyre::Result<PathBuf> {
    let directory = if let Ok(s) = std::env::var(ENV_CONFIG_DIR) {
        PathBuf::from(s)
    } else if let Some(proj_dirs) = ProjectDirs::from(PROJECT_QUALIFIER, PROJECT_ORGANIZATION, APPLICATION_NAME) {
        proj_dirs.config_local_dir().to_path_buf()
    } else {
        return Err(eyre::eyre!("Unable to find config directory for {}", APPLICATION_NAME));
    };
    Ok(directory)
}

pub fn create_dir_if_non_existent(path: &Path) -> eyre::Result<()> {
    if path.exists() {
        eprintln!("Directory exists already:\n{:?}", path.to_str()
            .expect("Path should be valid unicode."));
        Ok(())
    } else {
        eprintln!("Creating directory:\n{:?}", path.to_str());
        fs::create_dir(path)?;
        Ok(())
    }
}

pub fn mkdir_project_config_directory() -> eyre::Result<()> {
    let config_dir = get_config_dir()?;
    create_dir_if_non_existent(&config_dir)?;

    let data_dir = get_data_dir()?;
    create_dir_if_non_existent(&data_dir)?;

    Ok(())
}

pub fn parse_config_file() -> eyre::Result<AppConfig> {
    let file_path = get_config_dir()?.join(CONFIG_FILE_NAME);
    let file_contents = fs::read_to_string(file_path)?;
    let config = toml::from_str(&file_contents)?;
    Ok(config)
}