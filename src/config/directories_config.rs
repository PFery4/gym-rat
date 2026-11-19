use color_eyre::eyre::{self, OptionExt};
use directories::ProjectDirs;
use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::session::session_file::SessionFile;

pub const DEFAULT_SESSION_FILE_NAME: &str = "default_session.toml";
const ENV_DATA_DIR: &str = "HIIT_TUI_DATA_DIR";
const ENV_CONFIG_DIR: &str = "HIIT_TUI_CONFIG_DIR";
const PROJECT_QUALIFIER: &str = "";
const PROJECT_ORGANIZATION: &str = "";
const APPLICATION_NAME: &str = "hiit-tui-project";

fn create_dir_if_non_existent(dir_path: &Path) -> eyre::Result<()> {
    if dir_path.exists() {
        eprintln!("Directory exists already:\n{:?}", dir_path);
        Ok(())
    } else {
        eprintln!("Creating directory:\n{:?}", dir_path);
        fs::create_dir(dir_path)?;
        Ok(())
    }
}

fn list_valid_session_files(dir_path: &Path) -> eyre::Result<Vec<PathBuf>> {
    // list all the valid session files that are present under the provided directory.
    let mut session_files = Vec::new();

    for entry in fs::read_dir(dir_path)? {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            let file_path = entry.path();
            if let Ok(_) = SessionFile::try_from(file_path.as_path()) {
                session_files.push(file_path);
            }
        }
    }

    session_files.sort();
    Ok(session_files)
}

enum AppDirectoryType {
    Config,
    Data,
}

impl AppDirectoryType {
    fn get_path_candidate_access_means(&self) -> (&'static str, fn(&ProjectDirs) -> &Path) {
        match self {
            Self::Config => (ENV_CONFIG_DIR, ProjectDirs::config_local_dir),
            Self::Data => (ENV_DATA_DIR, ProjectDirs::data_local_dir),
        }
    }
}

#[derive(Clone, Debug)]
struct AppDirectory {
    path: PathBuf,
}

impl AppDirectory {
    fn get_path(&self) -> &Path {
        &self.path
    }
}

impl TryFrom<&Path> for AppDirectory {
    type Error = eyre::Report;

    fn try_from(value: &Path) -> Result<Self, Self::Error> {
        let Ok(true) = value.try_exists() else {
            return Err(eyre::eyre!("Error: Path does not exist:\n{:?}", value,));
        };
        Ok(Self {
            path: value.to_path_buf(),
        })
    }
}

impl TryFrom<(&ProjectDirs, AppDirectoryType)> for AppDirectory {
    type Error = eyre::Report;

    fn try_from(value: (&ProjectDirs, AppDirectoryType)) -> Result<Self, Self::Error> {
        let (project_dirs, directory_type) = value;
        let (env_var_name, proj_dirs_method) = directory_type.get_path_candidate_access_means();

        if let Ok(string_path) = std::env::var(env_var_name) {
            Self::try_from(PathBuf::from(string_path).as_path())
        } else {
            Self::try_from(proj_dirs_method(project_dirs))
        }
    }
}

#[derive(Clone, Debug)]
pub struct DirectoriesConfig {
    config_dir: AppDirectory,
    data_dir: AppDirectory,
    default_session_file_path: PathBuf,
}

impl DirectoriesConfig {
    pub fn try_new() -> eyre::Result<Self> {
        let project_dirs = ProjectDirs::from(
            PROJECT_QUALIFIER,
            PROJECT_ORGANIZATION,
            APPLICATION_NAME,
        )
        .ok_or_eyre(
            "Error: no valid home directory path could be retrieved from the operating system.",
        )?;

        let config_dir = AppDirectory::try_from((&project_dirs, AppDirectoryType::Config))?;
        let data_dir = AppDirectory::try_from((&project_dirs, AppDirectoryType::Data))?;
        let default_session_file_path = config_dir.get_path().join(DEFAULT_SESSION_FILE_NAME);

        Ok(Self {
            config_dir,
            data_dir,
            default_session_file_path,
        })
    }

    pub fn create_dirs_if_non_existent(&self) -> eyre::Result<()> {
        create_dir_if_non_existent(self.get_config_dir())?;
        create_dir_if_non_existent(self.get_data_dir())?;
        Ok(())
    }

    pub fn get_config_dir(&self) -> &Path {
        self.config_dir.get_path()
    }

    pub fn get_data_dir(&self) -> &Path {
        self.data_dir.get_path()
    }

    pub fn list_valid_session_files(&self) -> eyre::Result<Vec<PathBuf>> {
        list_valid_session_files(self.data_dir.get_path())
    }

    pub fn get_default_session_filepath(&self) -> &Path {
        &self.default_session_file_path
    }
}
