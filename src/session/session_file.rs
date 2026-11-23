use crate::{
    config::directories_config::DirectoriesConfig,
    session::{
        Session,
        session_file_handler::{AsAny, BoxClonable, ContainSession, HandleFile, HandleSessionFile},
        session_title::SessionTitle,
    },
};
use color_eyre::eyre::{self, OptionExt, eyre};
use std::{
    fs,
    path::{Path, PathBuf},
};
use toml_edit::{DocumentMut, Table};

#[derive(Clone, Debug, PartialEq)]
pub struct SessionFile {
    title: SessionTitle,
    save_directory: PathBuf,
    session: Session,
}

impl SessionFile {
    pub fn new(dir_config: &DirectoriesConfig, session: Session) -> Self {
        let save_directory = dir_config.get_data_dir().to_path_buf();

        let mut title = SessionTitle::from("New Session");
        let mut session_file_number = 1_usize;
        while save_directory.join(title.get_filename()).exists() {
            title.set_title(&format!("New Session ({})", session_file_number));
            session_file_number += 1;
        }

        Self {
            title,
            save_directory,
            session,
        }
    }

    pub fn get_session_title(&self) -> &SessionTitle {
        &self.title
    }

    pub fn set_session_title(&mut self, session_title: SessionTitle) {
        self.title = session_title
    }
}

impl TryFrom<&Path> for SessionFile {
    type Error = eyre::Report;

    fn try_from(value: &Path) -> Result<Self, Self::Error> {
        if !value.is_file() {
            return Err(eyre!("Error: path is not a file"));
        }
        let title = SessionTitle::try_from(value)?;

        let save_directory = value
            .parent()
            .ok_or_eyre("Error: file path has no parent directory")?;
        let session = Session::try_from(value)?;

        Ok(Self {
            title,
            save_directory: save_directory.to_path_buf(),
            session,
        })
    }
}

impl AsAny for SessionFile {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

impl ContainSession for SessionFile {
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

impl HandleFile for SessionFile {
    fn try_save(&self) -> eyre::Result<()> {
        let mut contents = DocumentMut::new();
        contents["title"] = toml_edit::value(self.title.get_title());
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

    fn file_path(&self) -> PathBuf {
        self.save_directory.join(self.title.get_filename())
    }
}

impl BoxClonable for SessionFile {
    fn clone_boxed(&self) -> Box<dyn HandleSessionFile> {
        Box::new(self.clone())
    }
}
