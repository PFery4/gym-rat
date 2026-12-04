use crate::{
    event::AppEvent,
    screens::{
        event_handling::KeyEventHandler,
        session_select::{
            ScreenState, SessionSelectScreen,
            session_edit_widget::event_handling::SelectScreenEvent as SessionEditEvent,
            session_list_widget::{
                SessionListWidgetMode, event_handling::SelectScreenEvent as SessionListEvent,
            },
        },
    },
    session::{Session, default_session_file, session_file::SessionFile},
};
use color_eyre::eyre;
use crossterm::event::KeyEvent;

fn handle_events_in_session_list_state(
    session_select_screen: &mut SessionSelectScreen,
    key_event: KeyEvent,
) -> eyre::Result<Option<AppEvent>> {
    match session_select_screen
        .session_list_widget
        .handle_events(key_event)?
    {
        Some(SessionListEvent::AppEvent(app_event)) => Ok(Some(app_event)),
        Some(SessionListEvent::EnterEditMode) => {
            match session_select_screen.session_list_widget.get_state().mode {
                SessionListWidgetMode::BrowseSessionList => {
                    if let None = session_select_screen
                        .session_list_widget
                        .get_state()
                        .session_list_state
                        .selected()
                    {
                        let dir_config = session_select_screen.session_list_widget.get_dir_config();
                        let session = Session::try_from(
                            dir_config
                                .get_config_dir()
                                .join(default_session_file::DEFAULT_SESSION_FILE_NAME)
                                .as_path(),
                        )?;

                        let session_file = SessionFile::new(dir_config, session);

                        session_select_screen
                            .session_edit_widget
                            .load_session_file(Box::new(session_file));
                    }

                    session_select_screen
                        .session_edit_widget
                        .initiate_edit_state();
                    session_select_screen.state = ScreenState::SessionEdit;
                    Ok(None)
                }
                SessionListWidgetMode::DefaultSession => {
                    session_select_screen
                        .session_edit_widget
                        .load_session_file(Box::new(
                            session_select_screen
                                .session_list_widget
                                .get_dir_config()
                                .try_get_default_session_file()?,
                        ));

                    session_select_screen
                        .session_edit_widget
                        .initiate_edit_state();
                    session_select_screen.state = ScreenState::SessionEdit;
                    Ok(None)
                }
            }
        }
        Some(SessionListEvent::UpdateDisplayedSession) => {
            session_select_screen.load_selected_session_into_display_widget();
            Ok(None)
        }
        None => Ok(None),
    }
}

fn handle_events_in_session_edit_state(
    session_select_screen: &mut SessionSelectScreen,
    key_event: KeyEvent,
) -> eyre::Result<()> {
    match session_select_screen
        .session_edit_widget
        .handle_events(key_event)
    {
        Some(SessionEditEvent::SaveSessionFile(session_file)) => {
            session_select_screen
                .session_list_widget
                .save_session_to_file(Box::new(&**session_file))?;
            session_select_screen
                .session_list_widget
                .update_session_files()?;
            session_select_screen
                .session_list_widget
                .update_default_session_file()?;
            session_select_screen.session_list_widget.reset_edit_state();
            session_select_screen
                .session_list_widget
                .select_session_file(Box::new(&**session_file));
            session_select_screen.load_selected_session_into_display_widget();
            Ok(())
        }
        Some(SessionEditEvent::StopEditingSession) => {
            session_select_screen.session_edit_widget.reset_edit_state();
            session_select_screen.state = ScreenState::SessionList;

            match session_select_screen
                .session_list_widget
                .get_selected_session_file()
            {
                Some(session_file) => {
                    session_select_screen
                        .session_edit_widget
                        .load_session_file(session_file.clone_boxed());
                }
                None => {
                    session_select_screen
                        .session_edit_widget
                        .reset_session_file();
                }
            }
            Ok(())
        }
        None => Ok(()),
    }
}

impl<'a> KeyEventHandler for SessionSelectScreen<'a> {
    fn handle_events(&mut self, key_event: KeyEvent) -> eyre::Result<Option<AppEvent>> {
        match self.state {
            ScreenState::SessionList => handle_events_in_session_list_state(self, key_event),
            ScreenState::SessionEdit => {
                handle_events_in_session_edit_state(self, key_event)?;
                return Ok(None);
            }
        }
    }
}
