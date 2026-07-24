use crate::{
    screens::session_select::editable_session_display_widget::input_parsing::title::SessionTitle,
    session::Session,
};
use color_eyre::eyre;
use std::{fs, path::Path};
use toml_edit::{DocumentMut, Table};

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

    pub fn get_session_title(&self) -> &SessionTitle {
        &self.session_title
    }

    pub fn disassemble(self) -> (SessionTitle, Session) {
        (self.session_title, self.session)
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
