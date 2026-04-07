use directories::{self, ProjectDirs};
use serde::Deserialize;
use std::{fs, io, path::{Path, PathBuf}};
use tokio::time::Duration;

const PROJECT_QUALIFIER: &str = "";
const PROJECT_ORGANIZATION: &str = "";
const APPLICATION_NAME: &str = "hiit-tui-project";
const SCHEDULES_DIR_NAME: &str = "schedules";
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

pub fn project_dirs() -> Option<ProjectDirs> {
    ProjectDirs::from(&PROJECT_QUALIFIER, &PROJECT_ORGANIZATION, &APPLICATION_NAME)
}

pub fn schedules_dir() -> Option<PathBuf> {
    Some(project_dirs()?.config_dir().join(SCHEDULES_DIR_NAME))
}

pub fn create_dir_if_non_existent(path: &Path) -> io::Result<()> {
    if path.exists() {
        eprintln!("Directory exists already:\n{:?}", path.to_str()
            .expect("Path should be valid unicode."));
        Ok(())
    } else {
        eprintln!("Creating directory:\n{:?}", path.to_str());
        fs::create_dir(path)
    }
}

pub fn mkdir_project_config_directory() {
    let Some(proj_dir) = project_dirs() else {
        panic!(
            "No valid home directory path could be retrieved from the operating system."
        )
    };

    // create config base directory
    create_dir_if_non_existent(proj_dir.config_dir())
        .expect("config directory should exist.");
    // verifying the directory was properly created
    assert!(proj_dir.config_dir().exists());

    // create schedules subdirectory        
    create_dir_if_non_existent(&schedules_dir().unwrap())
        .expect("schedules subdirectory of the config directory should exist.");
    // verifying the directory was properly created
    assert!(schedules_dir().unwrap().exists());
}

pub fn parse_config_file() -> AppConfig {
    let file_path = project_dirs().unwrap().config_dir().join(CONFIG_FILE_NAME);

    let file_contents = fs::read_to_string(file_path).unwrap();

    toml::from_str(&file_contents).unwrap()
}
