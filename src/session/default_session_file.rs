use crate::{
    config::directories_config::DirectoriesConfig,
    session::{
        Session,
        session_file_handler::{AsAny, BoxClonable, ContainSession, HandleFile, HandleSessionFile},
    },
};
use color_eyre::eyre::{self, OptionExt, eyre};
use std::{
    fs,
    path::{Path, PathBuf},
};
use toml_edit::{DocumentMut, Table};

pub use crate::config::directories_config::DEFAULT_SESSION_FILE_NAME;

pub fn create_default_session_file_if_non_existent(dir_path: &Path) -> eyre::Result<()> {
    let file_path = dir_path.join(DEFAULT_SESSION_FILE_NAME);

    if file_path.exists() {
        eprintln!("Default Session file exists already:\n{:?}", dir_path);
        Ok(())
    } else {
        eprintln!("Creating Default Session file:\n{:?}", dir_path);

        let mut document = DocumentMut::new();
        document.insert(
            "session",
            toml_edit::Item::Table(Table::from(&Session::default())),
        );

        fs::write(&file_path, document.to_string())?;
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DefaultSessionFile {
    save_directory: PathBuf,
    session: Session,
}

impl DefaultSessionFile {
    pub fn try_from_default_file(dir_config: &DirectoriesConfig) -> eyre::Result<Self> {
        let save_directory = dir_config.get_config_dir();
        let session = Session::try_from(save_directory.join(DEFAULT_SESSION_FILE_NAME).as_path())?;

        Ok(Self {
            save_directory: save_directory.to_path_buf(),
            session,
        })
    }

    pub fn hardcoded_default(dir_config: &DirectoriesConfig) -> Self {
        Self {
            save_directory: dir_config.get_config_dir().to_path_buf(),
            session: Session::default(),
        }
    }

    pub fn take_components(self) -> (PathBuf, Session) {
        (self.save_directory, self.session)
    }
}

impl TryFrom<&Path> for DefaultSessionFile {
    type Error = eyre::Report;

    fn try_from(value: &Path) -> Result<Self, Self::Error> {
        if !value.is_file() {
            return Err(eyre!("Error: path is not a file"));
        }
        let file_name = value
            .file_name()
            .ok_or_eyre("file path terminates in `..`")?
            .to_str()
            .ok_or_eyre("file name contains invalid Unicode data")?;

        if file_name != DEFAULT_SESSION_FILE_NAME {
            return Err(eyre!(
                "Error: file name is not the expected default file name: {}",
                DEFAULT_SESSION_FILE_NAME
            ));
        }

        let save_directory = value
            .parent()
            .ok_or_eyre("Error: file path has no parent directory")?;
        let session = Session::try_from(value)?;

        Ok(Self {
            save_directory: save_directory.to_path_buf(),
            session,
        })
    }
}

impl From<&DefaultSessionFile> for DocumentMut {
    fn from(value: &DefaultSessionFile) -> Self {
        let mut contents = Self::new();

        contents.insert(
            "session",
            toml_edit::Item::Table(Table::from(&value.session)),
        );

        contents
    }
}

impl AsAny for DefaultSessionFile {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

impl ContainSession for DefaultSessionFile {
    fn get_session(&self) -> &Session {
        &self.session
    }

    fn get_mut_session(&mut self) -> &mut Session {
        &mut self.session
    }

    fn set_session(&mut self, session: Session) {
        self.session = session;
    }
}

impl HandleFile for DefaultSessionFile {
    fn try_save(&self) -> eyre::Result<()> {
        fs::write(self.file_path(), DocumentMut::from(self).to_string())?;
        Ok(())
    }

    fn is_saved(&self) -> bool {
        let Ok(target) = Self::try_from(self.file_path().as_path()) else {
            return false;
        };
        *self == target
    }

    fn file_path(&self) -> PathBuf {
        self.save_directory.join(DEFAULT_SESSION_FILE_NAME)
    }
}

impl BoxClonable for DefaultSessionFile {
    fn clone_boxed(&self) -> Box<dyn HandleSessionFile> {
        Box::new(self.clone())
    }
}
