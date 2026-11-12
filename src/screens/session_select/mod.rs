use color_eyre::eyre;

use crate::{
    config::directories_config::DirectoriesConfig,
    screens::session_select::{
        session_edit_widget::SessionEditWidget, session_list_widget::SessionListWidget,
    },
};

pub mod event_handling;
pub mod session_edit_widget;
pub mod session_list_widget;
pub mod ui;

#[derive(Debug, Default)]
pub enum ScreenState {
    #[default]
    SessionList,
    SessionEdit,
}

#[derive(Debug)]
pub struct SessionSelectScreen {
    state: ScreenState,
    session_list_widget: SessionListWidget,
    session_edit_widget: SessionEditWidget,
    pub show_hints: bool,
}

impl SessionSelectScreen {
    pub fn load_selected_session_into_display_widget(&mut self) -> eyre::Result<()> {
        match self.session_list_widget.get_selected_session_file_path() {
            Some(file_path) => {
                self.session_edit_widget
                    .load_session_file_from_path(file_path)?;
            }
            None => {
                self.session_edit_widget.reset_session_file();
            }
        }
        Ok(())
    }
}

impl TryFrom<&DirectoriesConfig> for SessionSelectScreen {
    type Error = eyre::Report;

    fn try_from(value: &DirectoriesConfig) -> Result<Self, Self::Error> {
        Ok(Self {
            state: ScreenState::default(),
            session_list_widget: SessionListWidget::try_from(value)?,
            session_edit_widget: SessionEditWidget::default(),
            show_hints: false,
        })
    }
}
