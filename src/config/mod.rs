use color_eyre::eyre;
use directories::{self, ProjectDirs};
use serde::Deserialize;
use std::{
    fs,
    path::{Path, PathBuf},
};
use tokio::time::Duration;

pub mod defaults;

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
    pub sound_config: SoundConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            tick_fps: defaults::event::TICK_FPS,
            ff_rb_duration: defaults::timer::FF_RB_DURATION,
            init_delay_duration: defaults::session::INITIAL_DELAY,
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

enum AppDirectory {
    Config,
    Data,
}

impl AppDirectory {
    fn get_env_variable(&self) -> &str {
        match &self {
            AppDirectory::Config => ENV_CONFIG_DIR,
            AppDirectory::Data => ENV_DATA_DIR,
        }
    }

    fn get_descriptor(&self) -> &str {
        match &self {
            AppDirectory::Config => "config",
            AppDirectory::Data => "data",
        }
    }

    fn get_project_dirs_path_method(&self) -> fn(&ProjectDirs) -> &Path {
        match &self {
            AppDirectory::Config => ProjectDirs::config_local_dir,
            AppDirectory::Data => ProjectDirs::data_local_dir,
        }
    }
}

#[derive(Debug)]
pub struct DirectoriesConfig {
    config_dir: PathBuf,
    data_dir: PathBuf,
}

impl DirectoriesConfig {
    pub fn try_new() -> eyre::Result<Self> {
        let config_dir = Self::try_get_dir(AppDirectory::Config)?;
        let data_dir = Self::try_get_dir(AppDirectory::Data)?;

        Ok(Self {
            config_dir,
            data_dir,
        })
    }

    fn try_get_dir(dir: AppDirectory) -> eyre::Result<PathBuf> {
        let directory = if let Ok(s) = std::env::var(dir.get_env_variable()) {
            PathBuf::from(s)
        } else if let Some(proj_dirs) =
            ProjectDirs::from(PROJECT_QUALIFIER, PROJECT_ORGANIZATION, APPLICATION_NAME)
        {
            dir.get_project_dirs_path_method()(&proj_dirs).to_path_buf()
        } else {
            return Err(eyre::eyre!(
                "Unable to find {} directory for {}",
                dir.get_descriptor(),
                APPLICATION_NAME,
            ));
        };
        Ok(directory)
    }

    fn create_dir_if_non_existent(path: &Path) -> eyre::Result<()> {
        if path.exists() {
            eprintln!(
                "Directory exists already:\n{:?}",
                path.to_str().expect("Path should be valid unicode.")
            );
            Ok(())
        } else {
            eprintln!("Creating directory:\n{:?}", path.to_str());
            fs::create_dir(path)?;
            Ok(())
        }
    }

    pub fn create_dirs_if_non_existent(&self) -> eyre::Result<()> {
        Self::create_dir_if_non_existent(self.get_config_dir())?;
        Self::create_dir_if_non_existent(self.get_data_dir())?;
        Ok(())
    }

    pub fn get_config_dir(&self) -> &Path {
        self.config_dir.as_path()
    }

    pub fn get_data_dir(&self) -> &Path {
        self.data_dir.as_path()
    }

    pub fn try_get_app_config(&self) -> eyre::Result<AppConfig> {
        let file_path = self.config_dir.join(CONFIG_FILE_NAME);
        let file_contents = fs::read_to_string(file_path)?;
        let config = toml_edit::de::from_str(&file_contents)?;
        Ok(config)
    }
}
