use color_eyre::eyre::{self, OptionExt};
use directories::ProjectDirs;
use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::{
    config::app_config,
    session::{
        default_session_file::{self, DefaultSessionFile},
        session_file::SessionFile,
    },
};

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

fn list_valid_session_files(dir: &Path) -> eyre::Result<Vec<SessionFile>> {
    // list all the valid session files that are present under the provided directory.
    let mut dir_entries = fs::read_dir(dir)?
        .filter_map(Result::ok)
        .filter(|dir_entry| dir_entry.file_type().is_ok_and(|f| f.is_file()))
        .collect::<Vec<_>>();
    dir_entries.sort_by_key(|dir_entry| dir_entry.path());

    let mut session_files = vec![];
    for dir_entry in dir_entries {
        let file_path = dir_entry.path();
        if let Ok(session_file) = SessionFile::try_from(file_path.as_path()) {
            session_files.push(session_file);
        }
    }
    Ok(session_files)
}

fn get_dir_path(project_dirs: &ProjectDirs, directory_type: AppDirectoryType) -> PathBuf {
    let (env_var_name, proj_dirs_method) = directory_type.get_path_candidate_access_means();

    match std::env::var(env_var_name) {
        Ok(string_path) => PathBuf::from(string_path),
        Err(_) => proj_dirs_method(project_dirs).to_path_buf(),
    }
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

#[derive(Debug)]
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
        match value.exists() && value.is_dir() {
            true => Ok(Self {
                path: value.to_path_buf(),
            }),
            false => Err(eyre::eyre!(
                "Error: Path to directory does not exist:\n{:?}",
                value,
            )),
        }
    }
}

#[derive(Debug)]
pub struct DirectoriesConfig {
    config_dir: AppDirectory,
    data_dir: AppDirectory,
}

impl DirectoriesConfig {
    pub fn try_new(create_dirs: bool) -> eyre::Result<Self> {
        let project_dirs = ProjectDirs::from(
            PROJECT_QUALIFIER,
            PROJECT_ORGANIZATION,
            APPLICATION_NAME,
        )
        .ok_or_eyre(
            "Error: no valid home directory path could be retrieved from the operating system.",
        )?;

        let config_path = get_dir_path(&project_dirs, AppDirectoryType::Config);
        let data_path = get_dir_path(&project_dirs, AppDirectoryType::Data);

        if create_dirs {
            create_dir_if_non_existent(&config_path)?;
            create_dir_if_non_existent(&data_path)?;
        }
        let config_dir = AppDirectory::try_from(config_path.as_path())?;
        let data_dir = AppDirectory::try_from(data_path.as_path())?;

        Ok(Self {
            config_dir,
            data_dir,
        })
    }

    pub fn create_config_files_if_non_existent(&self) -> eyre::Result<()> {
        app_config::create_default_config_file_if_non_existent(self.get_config_dir())?;
        default_session_file::create_default_session_file_if_non_existent(self.get_config_dir())?;
        Ok(())
    }

    pub fn get_config_dir(&self) -> &Path {
        self.config_dir.get_path()
    }

    pub fn get_data_dir(&self) -> &Path {
        self.data_dir.get_path()
    }

    pub fn list_valid_session_files(&self) -> eyre::Result<Vec<SessionFile>> {
        list_valid_session_files(self.data_dir.get_path())
    }

    pub fn get_default_session_file(&self) -> DefaultSessionFile {
        DefaultSessionFile::try_from_default_file(self)
            .unwrap_or(DefaultSessionFile::hardcoded_default(self))
    }
}
