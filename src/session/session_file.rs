use crate::session::{Session, session_title::SessionTitle};
use color_eyre::eyre;
use std::{fs, path::Path};
use toml_edit::{DocumentMut, Table};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SessionFile {
    session_title: SessionTitle,
    session: Session,
}

impl SessionFile {
    pub fn new(session_title: SessionTitle, session: Session) -> Self {
        Self {
            session_title,
            session,
        }
    }

    pub fn try_from_file_otherwise_default(file_path: &Path) -> Self {
        match Self::try_from(file_path) {
            Ok(session_file) => session_file,
            Err(_) => Self::default(),
        }
    }

    pub fn get_session_title(&self) -> &SessionTitle {
        &self.session_title
    }

    pub fn set_session_title(&mut self, session_title: SessionTitle) {
        self.session_title = session_title;
    }

    pub fn get_session(&self) -> &Session {
        &self.session
    }

    pub fn get_mut_session(&mut self) -> &mut Session {
        &mut self.session
    }

    pub fn set_session(&mut self, session: Session) {
        self.session = session;
    }

    pub fn save(&self, directory: &Path) -> eyre::Result<()> {
        let path = directory.join(self.session_title.get_filename());
        let mut contents = DocumentMut::new();
        contents["title"] = toml_edit::value(self.session_title.get_title());
        contents.insert(
            "session",
            toml_edit::Item::Table(Table::from(&self.session)),
        );
        fs::write(path, contents.to_string())?;
        Ok(())
    }

    pub fn matches_filepath(&self, file_path: &Path) -> bool {
        let Ok(target) = Self::try_from(file_path) else {
            return false;
        };
        *self == target
    }
}

impl TryFrom<&Path> for SessionFile {
    type Error = eyre::Report;

    fn try_from(value: &Path) -> Result<Self, Self::Error> {
        let title = SessionTitle::try_from(value)?;
        let session = Session::try_from(value)?;
        Ok(Self {
            session_title: title,
            session,
        })
    }
}
