use color_eyre::eyre;
use ratatui::widgets::ListState;
use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::{
    app::parse::list_valid_session_files,
    config,
    screens::session_select::editable_session_display_widget::{
        SessionDisplayWidget, input_parsing::title::SessionTitle,
    },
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
        let file = session_files[0].clone();

        Ok(Self {
            session_files,
            list_state: ListState::default().with_selected(Some(0)),
            state: ScreenState::Default,
            session_display_widget: SessionDisplayWidget::new(Some(file), session, None),
            show_hints: false,
        })
    }

    pub fn update_session_files(&mut self) -> eyre::Result<()> {
        self.session_files = list_valid_session_files()?;
        self.list_state = ListState::default().with_selected(Some(0));
        Ok(())
    }

    pub fn update_session_display_widget(&mut self) -> eyre::Result<()> {
        let file_path = &self.get_selected_session_file().to_path_buf();
        self.session_display_widget.load_session_file(file_path);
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
        get_file_name(self.get_selected_session_file())
    }

    pub fn get_session_file_index(&self, file_name: &str) -> Option<usize> {
        let file_path = get_file_path(file_name);
        self.session_files
            .iter()
            .position(|elem| *elem == file_path)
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

    pub fn write_session_to_file(&self, path: &Path) -> eyre::Result<()> {
        let toml_table = toml::Table::from(self.session_display_widget.get_session());
        let table_string = toml_table.to_string();
        Ok(fs::write(path, table_string)?)
    }

    pub fn update_session_title(&mut self, old_title: Option<String>, new_title: SessionTitle) {
        if let Some(title) = old_title {
            let old_file_path = get_file_path(&title);
            fs::remove_file(old_file_path);
        }

        let save_path = get_file_path(new_title.get_value());
        self.write_session_to_file(&save_path);

        self.update_session_files();

        let index = self
            .get_session_file_index(new_title.get_value())
            .expect("todo: figure out whether this should be expected or not.");
        self.list_state = ListState::default().with_selected(Some(index));

        self.session_display_widget.set_file_path(Some(&save_path));
    }
}

pub fn get_file_name(file_path: &Path) -> String {
    file_path
        .file_prefix()
        .expect("todo: figure out whether this should be handled better.")
        .to_owned()
        .into_string()
        .expect("todo: figure out whether this should be handled better.")
}

pub fn get_file_path(file_name: &str) -> PathBuf {
    let mut file_path =
        config::get_data_dir().expect("todo: figure out a better way to handle this");
    file_path.push(file_name);
    file_path.set_extension("toml");
    file_path
}
