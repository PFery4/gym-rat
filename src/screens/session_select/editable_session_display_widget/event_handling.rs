use crossterm::event::{KeyCode, KeyEvent};

use crate::screens::session_select::editable_session_display_widget::{
    SessionDisplayWidget, SessionEditField, SetEditField,
};

pub enum SelectScreenEvent {
    SaveSessionToFile,
    StopEditingSession,
    ToggleHints,
}

impl SessionDisplayWidget {
    pub fn handle_events(&mut self, key_event: KeyEvent) -> Option<SelectScreenEvent> {
        let Some(session_edit_state) = &mut self.state else {
            panic!("self.state should always be Some(SessionEditState)");
        };

        match &mut session_edit_state.buffer {
            Some(string_buffer) => {
                match key_event.code {
                    KeyCode::Enter => {
                        match session_edit_state.field {
                            SessionEditField::Title => {
                                todo!();
                            }
                            SessionEditField::StartSet(SetEditField::Name) => {
                                let new_name = string_buffer.clone();
                                session_edit_state.buffer = None;

                                match self.session.get_mut_start_set() {
                                    Some(start_set) => {
                                        start_set.set_name(&new_name);
                                    }
                                    None => {
                                        self.session.set_start_set(&new_name);
                                    }
                                }
                            }
                            SessionEditField::StartSet(SetEditField::Duration) => {
                                todo!();
                            }
                            SessionEditField::Set(idx, SetEditField::Name) => {
                                todo!();
                            }
                            SessionEditField::Set(idx, SetEditField::Duration) => {
                                todo!();
                            }
                            SessionEditField::EndSet(SetEditField::Name) => {
                                todo!();
                            }
                            SessionEditField::EndSet(SetEditField::Duration) => {
                                todo!();
                            }
                            SessionEditField::Repeat => {
                                // check the input is interpretable as a valid int
                                let new_repeat = string_buffer.parse::<usize>().unwrap();
                                session_edit_state.buffer = None;

                                // then set the repeat to this value
                                self.session.get_mut_setblock().set_repeat(new_repeat);
                            }
                            SessionEditField::Intermission(SetEditField::Name) => {
                                todo!();
                            }
                            SessionEditField::Intermission(SetEditField::Duration) => {
                                todo!();
                            }
                        }

                        return Some(SelectScreenEvent::SaveSessionToFile);
                    }
                    KeyCode::Backspace => {
                        string_buffer.pop();
                    }
                    KeyCode::Esc => {
                        session_edit_state.buffer = None;
                    }
                    KeyCode::Char(value) => {
                        string_buffer.push(value);
                    }
                    _ => {}
                }
            }
            None => {
                match key_event.code {
                    KeyCode::Esc => {
                        // self.state = ScreenState::Default;
                        self.reset_edit_state();
                        return Some(SelectScreenEvent::StopEditingSession);
                    }
                    KeyCode::Char('h') => {
                        return Some(SelectScreenEvent::ToggleHints);
                    }
                    KeyCode::Char('k') | KeyCode::Up => {
                        self.cycle_edit_field_previous();
                    }
                    KeyCode::Char('j') | KeyCode::Down => {
                        self.cycle_edit_field_next();
                    }
                    KeyCode::Char('e') | KeyCode::Enter => {
                        // begin writing into a buffer
                        session_edit_state.buffer = Some(String::default());
                    }
                    _ => {
                        todo!()
                    }
                }
            }
        }

        None
    }
}
