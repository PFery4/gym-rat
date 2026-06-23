use crate::session::Session;
use color_eyre::eyre;

pub mod event_handling;
pub mod ui;

#[derive(Debug)]
pub enum SetField {
    Name,
    Duration,
}

#[derive(Debug)]
pub enum SetEntry {
    StartSet,
    EndSet,
    Set(usize),
    Intermission,
}

#[derive(Debug)]
pub enum NonSetEntry {
    Title,
    Repeat,
}

#[derive(Debug)]
pub enum SessionEntry {
    Set(SetEntry),
    NonSet(NonSetEntry),
}

#[derive(Debug)]
pub struct SessionEditState {
    entry: SessionEntry,
    field: SetField,
    buffer: Option<String>,
}

impl Default for SessionEditState {
    fn default() -> Self {
        Self {
            entry: SessionEntry::NonSet(NonSetEntry::Title),
            field: SetField::Name,
            buffer: None,
        }
    }
}

#[derive(Debug)]
pub struct SessionDisplayWidget {
    title: String,
    session: Session,
    state: Option<SessionEditState>,
}

impl SessionDisplayWidget {
    pub fn new(title: &str, session: Session, state: Option<SessionEditState>) -> Self {
        Self {
            title: title.to_string(),
            session,
            state,
        }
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

    pub fn get_title(&self) -> &str {
        &self.title
    }

    pub fn set_title(&mut self, title: &str) {
        self.title = title.to_string();
    }

    pub fn initiate_edit_state(&mut self) {
        self.state = Some(SessionEditState::default());
    }

    pub fn reset_edit_state(&mut self) {
        self.state = None;
    }

    pub fn select_next_entry(&mut self) -> eyre::Result<()> {
        let Some(edit_state) = &mut self.state else {
            return Err(eyre::eyre!(
                "self.state should be Some(SessionEditState{{ ... }})."
            ));
        };
        match edit_state.entry {
            SessionEntry::NonSet(NonSetEntry::Title) => {
                edit_state.entry = SessionEntry::Set(SetEntry::StartSet);
            }
            SessionEntry::Set(SetEntry::StartSet) => {
                edit_state.entry = SessionEntry::Set(SetEntry::Set(0));
            }
            SessionEntry::Set(SetEntry::Set(idx)) => {
                if idx == self.session.get_setblock().get_sets().len() - 1 {
                    edit_state.entry = SessionEntry::Set(SetEntry::EndSet);
                } else {
                    edit_state.entry = SessionEntry::Set(SetEntry::Set(idx + 1));
                }
            }
            SessionEntry::Set(SetEntry::EndSet) => {
                edit_state.entry = SessionEntry::NonSet(NonSetEntry::Repeat);
            }
            SessionEntry::NonSet(NonSetEntry::Repeat) => {
                edit_state.entry = SessionEntry::Set(SetEntry::Intermission);
            }
            SessionEntry::Set(SetEntry::Intermission) => {
                edit_state.entry = SessionEntry::NonSet(NonSetEntry::Title);
            }
        }
        Ok(())
    }

    pub fn select_previous_entry(&mut self) -> eyre::Result<()> {
        let Some(edit_state) = &mut self.state else {
            return Err(eyre::eyre!(
                "self.state should be Some(SessionEditState{{ ... }})."
            ));
        };
        match edit_state.entry {
            SessionEntry::NonSet(NonSetEntry::Title) => {
                edit_state.entry = SessionEntry::Set(SetEntry::Intermission);
            }
            SessionEntry::Set(SetEntry::StartSet) => {
                edit_state.entry = SessionEntry::NonSet(NonSetEntry::Title);
            }
            SessionEntry::Set(SetEntry::Set(idx)) => {
                if idx == 0 {
                    edit_state.entry = SessionEntry::Set(SetEntry::StartSet);
                } else {
                    edit_state.entry = SessionEntry::Set(SetEntry::Set(idx - 1));
                }
            }
            SessionEntry::Set(SetEntry::EndSet) => {
                edit_state.entry = SessionEntry::Set(SetEntry::Set(
                    self.session.get_setblock().get_sets().len() - 1,
                ));
            }
            SessionEntry::NonSet(NonSetEntry::Repeat) => {
                edit_state.entry = SessionEntry::Set(SetEntry::EndSet);
            }
            SessionEntry::Set(SetEntry::Intermission) => {
                edit_state.entry = SessionEntry::NonSet(NonSetEntry::Repeat);
            }
        }
        Ok(())
    }

    pub fn toggle_set_edit_field(&mut self) {
        if let Some(state) = &mut self.state {
            match state.field {
                SetField::Name => {
                    state.field = SetField::Duration;
                }
                SetField::Duration => {
                    state.field = SetField::Name;
                }
            }
        }
    }
}
