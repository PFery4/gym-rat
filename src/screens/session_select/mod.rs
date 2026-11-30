use color_eyre::eyre;

use crate::{
    config::{
        app_config::AppConfig, colour_config::ColourConfig, directories_config::DirectoriesConfig,
    },
    screens::session_select::{
        session_edit_widget::SessionEditWidget, session_list_widget::SessionListWidget,
    },
    ui::colour_scheme::ColourScheme,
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
pub struct SessionSelectScreen<'a> {
    state: ScreenState,
    session_list_widget: SessionListWidget<'a>,
    session_edit_widget: SessionEditWidget<'a>,
}

impl<'a> SessionSelectScreen<'a> {
    pub fn try_new(
        app_config: &'a AppConfig,
        directories_config: &'a DirectoriesConfig,
        colour_config: &ColourConfig,
    ) -> eyre::Result<Self> {
        let colour_scheme = ColourScheme::try_from(colour_config)?;

        Ok(Self {
            state: ScreenState::default(),
            session_list_widget: SessionListWidget::try_new(directories_config, &colour_scheme)?,
            session_edit_widget: SessionEditWidget::new(app_config, &colour_scheme),
        })
    }

    fn load_selected_session_into_display_widget(&mut self) {
        match self.session_list_widget.get_selected_session_file() {
            Some(session_file) => {
                self.session_edit_widget
                    .load_session_file(session_file.clone_boxed());
            }
            None => {
                self.session_edit_widget.reset_session_file();
            }
        }
    }

    pub fn tick(&mut self) {
        self.session_edit_widget.tick();
    }
}
