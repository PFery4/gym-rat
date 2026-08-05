use color_eyre::eyre;
use directories::ProjectDirs;
use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::session::session_file::SessionFile;

const DEFAULT_SESSION_FILE_NAME: &str = "default_session.toml";
const ENV_DATA_DIR: &str = "HIIT_TUI_DATA_DIR";
const ENV_CONFIG_DIR: &str = "HIIT_TUI_CONFIG_DIR";
const PROJECT_QUALIFIER: &str = "";
const PROJECT_ORGANIZATION: &str = "";
const APPLICATION_NAME: &str = "hiit-tui-project";

fn list_valid_session_files(directory: &Path) -> eyre::Result<Vec<PathBuf>> {
    // list all the valid session files that are present under the provided directory.
    let mut session_files = Vec::new();

    for entry in fs::read_dir(directory)? {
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

#[derive(Debug)]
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

#[derive(Clone, Debug)]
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
            eprintln!("Directory exists already:\n{:?}", path);
            Ok(())
        } else {
            eprintln!("Creating directory:\n{:?}", path);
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

    pub fn list_valid_session_files(&self) -> eyre::Result<Vec<PathBuf>> {
        list_valid_session_files(&self.data_dir)
    }

    pub fn get_default_session_filepath(&self) -> PathBuf {
        self.config_dir.join(DEFAULT_SESSION_FILE_NAME)
    }
}
