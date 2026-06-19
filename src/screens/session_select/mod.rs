use color_eyre::eyre;
use ratatui::widgets::ListState;
use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::{
    app::parse::list_valid_session_files,
    screens::session_select::editable_session_display_widget::SessionDisplayWidget,
    session::Session,
};

pub mod editable_session_display_widget;
pub mod event_handling;
pub mod ui;

#[derive(Debug)]
pub enum ScreenState {
    Default,
    DeletePopup,
    SessionEdit,
}

#[derive(Debug)]
pub struct SessionSelectScreen {
    session_files: Vec<PathBuf>,
    list_state: ListState,
    state: ScreenState,
    session_display_widget: SessionDisplayWidget,
    pub show_hints: bool,
}

impl SessionSelectScreen {
    pub fn new(session_files: Vec<PathBuf>) -> eyre::Result<Self> {
        let session = Session::try_from(session_files[0].as_path())?;
        let title = session_files[0]
            .file_prefix()
            .expect("Session file names should always have a valid file prefix.")
            .to_owned()
            .into_string()
            .expect("String conversion should never fail.");

        Ok(Self {
            session_files,
            list_state: ListState::default().with_selected(Some(0)),
            state: ScreenState::Default,
            session_display_widget: SessionDisplayWidget::new(&title, session, None),
            show_hints: false,
        })
    }

    pub fn update_session_files(&mut self) -> eyre::Result<()> {
        self.session_files = list_valid_session_files()?;
        Ok(())
    }

    pub fn update_session_display_widget(&mut self) -> eyre::Result<()> {
        self.session_display_widget
            .set_session(Session::try_from(self.get_selected_session_file())?);
        self.session_display_widget
            .set_title(&self.get_selected_session_title());
        Ok(())
    }

    pub fn get_selected_session_file(&self) -> &Path {
        self.session_files[self
            .list_state
            .selected()
            .expect("self.list_state always has an item selected.")]
        .as_path()
    }

    pub fn get_selected_session_title(&self) -> String {
        self.get_selected_session_file()
            .file_prefix()
            .expect("Session file names should always have a valid file prefix.")
            .to_owned()
            .into_string()
            .expect("String conversion should never fail.")
    }

    pub fn select_next_session(&mut self) -> eyre::Result<()> {
        let index = self
            .list_state
            .selected()
            .expect("self.list_state always has an item selected.");
        if index == self.session_files.len() - 1 {
            *self.list_state.selected_mut() = Some(0);
        } else {
            *self.list_state.selected_mut() = Some(index + 1);
        }
        self.update_session_display_widget()?;
        Ok(())
    }

    pub fn select_previous_session(&mut self) -> eyre::Result<()> {
        let index = self
            .list_state
            .selected()
            .expect("self.list_state always has an item selected.");
        if index == 0 {
            *self.list_state.selected_mut() = Some(self.session_files.len() - 1);
        } else {
            *self.list_state.selected_mut() = Some(index - 1);
        }
        self.update_session_display_widget()?;
        Ok(())
    }

    pub fn save_session_to_file(&self) -> eyre::Result<()> {
        let toml_table = toml::Table::from(
            self.session_display_widget.get_session(), // self.get_selected_session()
        );
        let table_string = toml_table.to_string();
        let path = self.get_selected_session_file();
        Ok(fs::write(path, table_string)?)
    }
}
