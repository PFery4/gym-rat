use color_eyre::eyre::{self, OptionExt};
use ratatui::widgets::ListState;
use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::{
    app::parse::list_valid_session_files,
    screens::session_select::editable_session_display_widget::{
        SessionDisplayWidget, input_parsing::title::SessionTitle,
    },
    session::session_file,
};

pub mod editable_session_display_widget;
pub mod event_handling;
pub mod ui;

#[derive(Debug, Default)]
pub enum ScreenState {
    #[default]
    Default,
    DeletePopup,
    NewSessionPopup(String),
    SessionEdit,
}

#[derive(Debug, Default)]
pub struct SessionSelectScreen {
    session_files: Vec<PathBuf>,
    list_state: ListState,
    state: ScreenState,
    session_display_widget: SessionDisplayWidget,
    pub show_hints: bool,
}

impl SessionSelectScreen {
    pub fn new(session_files: Vec<PathBuf>) -> Self {
        Self {
            session_files,
            ..Self::default()
        }
    }

    pub fn update_session_files(&mut self) -> eyre::Result<()> {
        self.session_files = list_valid_session_files()?;
        self.list_state = ListState::default();
        Ok(())
    }

    pub fn update_session_display_widget(&mut self) {
        let selected_file = self
            .get_selected_session_file()
            .map(|item| item.to_path_buf());
        if let Some(file) = selected_file {
            self.session_display_widget.load_session_file(&file);
        }
    }

    pub fn get_selected_session_file(&self) -> Option<&Path> {
        Some(self.session_files[self.list_state.selected()?].as_path())
    }

    pub fn get_selected_session_title(&self) -> Option<String> {
        Some(
            session_file::get_file_name(self.get_selected_session_file()?)
                .expect("Failed to get file name"),
        )
    }

    pub fn get_session_file_index(&self, file_name: &str) -> Option<usize> {
        let file_path = session_file::get_file_path(file_name).expect("Failed to get file path");
        self.session_files
            .iter()
            .position(|elem| *elem == file_path)
    }

    pub fn select_next_session(&mut self) {
        match self.list_state.selected() {
            None => {
                self.list_state.select(Some(0));
            }
            Some(index) => {
                self.list_state
                    .select(Some((index + 1) % self.session_files.len()));
            }
        }
        self.update_session_display_widget();
    }

    pub fn select_previous_session(&mut self) {
        match self.list_state.selected() {
            None => {
                self.list_state.select(Some(self.session_files.len() - 1));
            }
            Some(index) => {
                let files_len = self.session_files.len();
                self.list_state
                    .select(Some((files_len + index - 1) % files_len));
            }
        }
        self.update_session_display_widget();
    }

    pub fn write_session_to_file(&self, path: &Path) -> eyre::Result<()> {
        let toml_table = toml::Table::from(
            self.session_display_widget
                .get_session()
                .ok_or_eyre("No Session currently loaded within the Editor: no Session to save")?,
        );
        let table_string = toml_table.to_string();
        Ok(fs::write(path, table_string)?)
    }

    pub fn update_session_title(
        &mut self,
        old_title: Option<String>,
        new_title: SessionTitle,
    ) -> eyre::Result<()> {
        if let Some(title) = old_title {
            let old_file_path = session_file::get_file_path(&title)?;
            fs::remove_file(old_file_path)?;
        }

        let save_path = session_file::get_file_path(new_title.get_value())?;
        self.write_session_to_file(&save_path)?;

        self.update_session_files()?;

        let index = self
            .get_session_file_index(new_title.get_value())
            .ok_or_eyre(
                "A file has been saved with the new title \
                and the list of session files has been updated: \
                finding a valid session file index should not fail.",
            )?;
        self.list_state = ListState::default().with_selected(Some(index));

        self.session_display_widget.set_file_path(Some(&save_path));

        Ok(())
    }
}
