use crate::{
    config::directories_config::DirectoriesConfig,
    session::{
        default_session_file::DefaultSessionFile,
        session_file::SessionFile,
        session_file_handler::{HandleFile, HandleSessionFile},
    },
    ui::colour_scheme::ColourScheme,
};
use color_eyre::eyre;
use ratatui::widgets::TableState;
use std::fs;

pub mod event_handling;
mod ui;

#[derive(Debug, Default)]
pub enum SessionListWidgetMode {
    #[default]
    BrowseSessionList,
    DefaultSession,
}

#[derive(Debug)]
pub struct SessionListWidgetState {
    pub mode: SessionListWidgetMode,
    pub session_list_state: TableState,
    pub default_session_button_state: TableState,
    pub delete_session_popup: bool,
}

impl Default for SessionListWidgetState {
    fn default() -> Self {
        Self {
            mode: SessionListWidgetMode::default(),
            session_list_state: TableState::default().with_selected_column(1),
            default_session_button_state: TableState::default().with_selected_column(1),
            delete_session_popup: false,
        }
    }
}

impl SessionListWidgetState {
    fn select_next(&mut self, n_session_files: usize) {
        if n_session_files == 0 {
            self.mode = SessionListWidgetMode::DefaultSession;
            self.session_list_state.select(None);
            self.default_session_button_state.select_first();
        } else {
            match self.mode {
                SessionListWidgetMode::BrowseSessionList => {
                    if let Some(row_idx) = self.session_list_state.selected()
                        && row_idx == n_session_files - 1
                    {
                        self.mode = SessionListWidgetMode::DefaultSession;
                        self.session_list_state.select(None);
                        self.default_session_button_state.select_first();
                    } else {
                        self.session_list_state.select_next();
                    }
                }
                SessionListWidgetMode::DefaultSession => {
                    self.mode = SessionListWidgetMode::BrowseSessionList;
                    self.default_session_button_state.select(None);
                    self.session_list_state.select_first();
                }
            }
        }
    }

    fn select_previous(&mut self, n_session_files: usize) {
        if n_session_files == 0 {
            self.mode = SessionListWidgetMode::DefaultSession;
            self.session_list_state.select(None);
            self.default_session_button_state.select_first();
        } else {
            match self.mode {
                SessionListWidgetMode::BrowseSessionList => {
                    if let Some(row_idx) = self.session_list_state.selected()
                        && row_idx != 0
                    {
                        self.session_list_state.select_previous();
                    } else {
                        self.mode = SessionListWidgetMode::DefaultSession;
                        self.session_list_state.select(None);
                        self.default_session_button_state.select_first();
                    }
                }
                SessionListWidgetMode::DefaultSession => {
                    self.mode = SessionListWidgetMode::BrowseSessionList;
                    self.default_session_button_state.select(None);
                    self.session_list_state.select(Some(n_session_files - 1));
                }
            }
        }
    }
}

#[derive(Debug)]
pub struct SessionListWidget<'a> {
    dir_config: &'a DirectoriesConfig,
    session_files: Vec<SessionFile>,
    default_session_file: DefaultSessionFile,
    state: SessionListWidgetState,
    colour_scheme: ColourScheme,
}

impl<'a> SessionListWidget<'a> {
    pub fn try_new(
        directories_config: &'a DirectoriesConfig,
        colour_scheme: &ColourScheme,
    ) -> eyre::Result<Self> {
        Ok(Self {
            dir_config: directories_config,
            session_files: directories_config.list_valid_session_files()?,
            default_session_file: directories_config.try_get_default_session_file()?,
            state: SessionListWidgetState::default(),
            colour_scheme: colour_scheme.clone(),
        })
    }

    pub fn get_dir_config(&self) -> &DirectoriesConfig {
        &self.dir_config
    }

    pub fn get_state(&self) -> &SessionListWidgetState {
        &self.state
    }

    pub fn reset_edit_state(&mut self) {
        self.state = SessionListWidgetState::default();
    }

    pub fn update_session_files(&mut self) -> eyre::Result<()> {
        self.session_files = self.dir_config.list_valid_session_files()?;
        Ok(())
    }

    pub fn update_default_session_file(&mut self) -> eyre::Result<()> {
        self.default_session_file = self.dir_config.try_get_default_session_file()?;
        Ok(())
    }

    pub fn get_selected_session_file(&self) -> Option<Box<&dyn HandleSessionFile>> {
        match self.state.mode {
            SessionListWidgetMode::DefaultSession => Some(Box::new(&self.default_session_file)),
            SessionListWidgetMode::BrowseSessionList => self
                .session_files
                .get(self.state.session_list_state.selected()?)
                .map(|session_file| Box::new(session_file as &dyn HandleSessionFile)),
        }
    }

    pub fn select_session_file(&mut self, session_file: Box<&dyn HandleSessionFile>) {
        if let Some(custom_file) = session_file.as_any().downcast_ref::<SessionFile>() {
            self.state.session_list_state.select(
                self.session_files
                    .iter()
                    .position(|session_file| *session_file == *custom_file),
            );
            self.state.default_session_button_state.select(None);
            self.state.mode = SessionListWidgetMode::BrowseSessionList;
        } else if let Some(_) = session_file.as_any().downcast_ref::<DefaultSessionFile>() {
            self.state.default_session_button_state.select(Some(1));
            self.state.session_list_state.select(None);
            self.state.mode = SessionListWidgetMode::DefaultSession;
        }
    }

    fn select_next_session_file(&mut self) {
        self.state.select_next(self.session_files.len());
    }

    fn select_previous_session_file(&mut self) {
        self.state.select_previous(self.session_files.len());
    }

    pub fn save_session_to_file(
        &mut self,
        session_file: Box<&dyn HandleSessionFile>,
    ) -> eyre::Result<()> {
        if let SessionListWidgetMode::BrowseSessionList = self.state.mode
            && let Some(file) = session_file.as_any().downcast_ref::<SessionFile>()
            && let Some(selected_file) = self
                .state
                .session_list_state
                .selected()
                .map(|idx| &self.session_files[idx])
            && file.get_session_title() != selected_file.get_session_title()
        {
            fs::remove_file(selected_file.file_path())?;
        };

        session_file.try_save()?;
        Ok(())
    }
}
