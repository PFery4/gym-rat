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

#[derive(Debug)]
enum AppDirectory {
    Config,
    Data,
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

    fn try_get_dir(app_dir: AppDirectory) -> eyre::Result<PathBuf> {
        let (env_var_name, proj_dirs_method, descriptor): (&str, fn(&ProjectDirs) -> &Path, &str) =
            match app_dir {
                AppDirectory::Config => (ENV_CONFIG_DIR, ProjectDirs::config_local_dir, "config"),
                AppDirectory::Data => (ENV_DATA_DIR, ProjectDirs::data_local_dir, "data"),
            };

        let directory = if let Ok(s) = std::env::var(env_var_name) {
            PathBuf::from(s)
        } else if let Some(proj_dirs) =
            ProjectDirs::from(PROJECT_QUALIFIER, PROJECT_ORGANIZATION, APPLICATION_NAME)
        {
            proj_dirs_method(&proj_dirs).to_path_buf()
        } else {
            return Err(eyre::eyre!(
                "Unable to find {} directory for {}",
                descriptor,
                APPLICATION_NAME,
            ));
        };
        Ok(directory)
    }

    pub fn create_dirs_if_non_existent(&self) -> eyre::Result<()> {
        create_dir_if_non_existent(self.get_config_dir())?;
        create_dir_if_non_existent(self.get_data_dir())?;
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
