use crate::{
    config::directories_config::DirectoriesConfig,
    session::{
        Session,
        session_file_handler::{SessionContainer, SessionFileWriter},
        session_title::SessionTitle,
    },
};
use color_eyre::eyre::{self, OptionExt, eyre};
use std::{
    fs,
    path::{Path, PathBuf},
};
use toml_edit::{DocumentMut, Table};

pub use crate::config::directories_config::DEFAULT_SESSION_FILE_NAME;

#[derive(Clone, Debug, Default, PartialEq)]
pub enum SessionFileID {
    #[default]
    DefaultSessionFile,
    CustomSessionFile(SessionTitle),
}

#[derive(Clone, Debug, PartialEq)]
pub struct SessionFile {
    id: SessionFileID,
    save_directory: PathBuf,
    session: Session,
}

impl SessionFile {
    pub fn new(dir_config: &DirectoriesConfig, session: Session) -> Self {
        let save_directory = dir_config.get_data_dir().to_path_buf();

        let mut session_title = SessionTitle::from("New Session");
        let mut session_file_number = 1_usize;
        while save_directory.join(session_title.get_filename()).exists() {
            session_title.set_title(&format!("New Session ({})", session_file_number));
            session_file_number += 1;
        }
        let id = SessionFileID::CustomSessionFile(session_title);

        Self {
            id,
            save_directory,
            session,
        }
    }

    pub fn try_from_default_file(dir_config: &DirectoriesConfig) -> eyre::Result<Self> {
        let id = SessionFileID::default();
        let save_directory = dir_config.get_config_dir();
        let session = Session::try_from(save_directory.join(DEFAULT_SESSION_FILE_NAME).as_path())?;

        Ok(Self {
            id,
            save_directory: save_directory.to_path_buf(),
            session,
        })
    }

    pub fn file_path(&self) -> PathBuf {
        match &self.id {
            SessionFileID::DefaultSessionFile => {
                self.save_directory.join(DEFAULT_SESSION_FILE_NAME)
            }
            SessionFileID::CustomSessionFile(session_title) => {
                self.save_directory.join(session_title.get_filename())
            }
        }
    }

    pub fn get_id(&self) -> &SessionFileID {
        &self.id
    }

    pub fn get_mut_id(&mut self) -> &mut SessionFileID {
        &mut self.id
    }
}

impl TryFrom<&Path> for SessionFile {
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

        let id = if file_name == DEFAULT_SESSION_FILE_NAME {
            SessionFileID::DefaultSessionFile
        } else {
            SessionFileID::CustomSessionFile(SessionTitle::try_from(value)?)
        };

        let save_directory = value
            .parent()
            .ok_or_eyre("Error: file path has no parent directory")?;
        let session = Session::try_from(value)?;

        Ok(Self {
            id,
            save_directory: save_directory.to_path_buf(),
            session,
        })
    }
}

impl SessionContainer for SessionFile {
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

impl SessionFileWriter for SessionFile {
    fn try_save(&self) -> eyre::Result<()> {
        let mut contents = DocumentMut::new();

        if let SessionFileID::CustomSessionFile(session_title) = &self.id {
            contents["title"] = toml_edit::value(session_title.get_title());
        }
        contents.insert(
            "session",
            toml_edit::Item::Table(Table::from(&self.session)),
        );
        fs::write(self.file_path(), contents.to_string())?;
        Ok(())
    }

    fn is_saved(&self) -> bool {
        let Ok(target) = Self::try_from(self.file_path().as_path()) else {
            return false;
        };
        *self == target
    }
}
