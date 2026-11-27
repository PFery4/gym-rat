use crate::{
    session::{default_session_file::DefaultSessionFile, session_file_handler::HandleSessionFile},
    ui::colour_scheme::ColourScheme,
};

pub mod event_handling;
pub mod ui;

#[derive(Debug, Default)]
pub enum SetField {
    #[default]
    Name,
    Duration,
}

impl SetField {
    fn toggle(&self) -> Self {
        match self {
            Self::Name => Self::Duration,
            Self::Duration => Self::Name,
        }
    }
}

#[derive(Debug)]
pub enum SetEntry {
    StartSet,
    EndSet,
    Set(usize),
    Intermission,
}

#[derive(Debug, Default)]
pub enum NonSetEntry {
    #[default]
    Title,
    Repeat,
}

#[derive(Debug)]
pub enum SessionEntry {
    Set(SetEntry),
    NonSet(NonSetEntry),
}

impl SessionEntry {
    fn next(&self, session_file: &Box<dyn HandleSessionFile>) -> Self {
        match self {
            Self::NonSet(NonSetEntry::Title) => Self::Set(SetEntry::StartSet),
            Self::Set(SetEntry::StartSet) => Self::Set(SetEntry::Set(0)),
            Self::Set(SetEntry::Set(idx)) => {
                if *idx == session_file.get_session().get_setblock().get_sets().len() - 1 {
                    Self::NonSet(NonSetEntry::Repeat)
                } else {
                    Self::Set(SetEntry::Set(idx + 1))
                }
            }
            Self::NonSet(NonSetEntry::Repeat) => Self::Set(SetEntry::Intermission),
            Self::Set(SetEntry::Intermission) => Self::Set(SetEntry::EndSet),
            Self::Set(SetEntry::EndSet) => {
                if let Some(_) = session_file.as_any().downcast_ref::<DefaultSessionFile>() {
                    Self::Set(SetEntry::StartSet)
                } else {
                    Self::NonSet(NonSetEntry::Title)
                }
            }
        }
    }

    fn prev(&self, session_file: &Box<dyn HandleSessionFile>) -> Self {
        match self {
            Self::NonSet(NonSetEntry::Title) => Self::Set(SetEntry::EndSet),
            Self::Set(SetEntry::StartSet) => {
                if let Some(_) = session_file.as_any().downcast_ref::<DefaultSessionFile>() {
                    Self::Set(SetEntry::EndSet)
                } else {
                    Self::NonSet(NonSetEntry::Title)
                }
            }
            Self::Set(SetEntry::Set(idx)) => {
                if *idx == 0 {
                    Self::Set(SetEntry::StartSet)
                } else {
                    Self::Set(SetEntry::Set(idx - 1))
                }
            }
            Self::NonSet(NonSetEntry::Repeat) => Self::Set(SetEntry::Set(
                session_file.get_session().get_setblock().get_sets().len() - 1,
            )),
            Self::Set(SetEntry::Intermission) => Self::NonSet(NonSetEntry::Repeat),
            Self::Set(SetEntry::EndSet) => Self::Set(SetEntry::Intermission),
        }
    }
}

impl Default for SessionEntry {
    fn default() -> Self {
        Self::NonSet(NonSetEntry::default())
    }
}

#[derive(Debug)]
pub struct SessionEditState {
    entry: SessionEntry,
    field: SetField,
    buffer: Option<String>,
    show_error_warning: Option<ErrorWarning>,
}

impl SessionEditState {
    pub fn select_next_entry(&mut self, session_file: &Box<dyn HandleSessionFile>) {
        self.entry = self.entry.next(session_file);
    }

    pub fn select_previous_entry(&mut self, session_file: &Box<dyn HandleSessionFile>) {
        self.entry = self.entry.prev(session_file);
    }

    pub fn toggle_set_field(&mut self) {
        self.field = self.field.toggle();
    }
}

#[derive(Debug)]
pub enum ErrorWarning {
    RepeatError,
    DurationError,
}

#[derive(Debug)]
pub struct SessionEditWidget {
    session_file: Option<Box<dyn HandleSessionFile>>,
    state: Option<SessionEditState>,
    colour_scheme: ColourScheme,
}

impl SessionEditWidget {
    pub fn new(colour_scheme: &ColourScheme) -> Self {
        Self {
            session_file: None,
            state: None,
            colour_scheme: colour_scheme.clone(),
        }
    }

    fn session_file_is_saved(&self) -> bool {
        match &self.session_file {
            Some(session_file) => session_file.is_saved(),
            _ => false,
        }
    }

    pub fn load_session_file(&mut self, session_file: Box<dyn HandleSessionFile>) {
        self.session_file = Some(session_file);
    }

    pub fn reset_session_file(&mut self) {
        self.session_file = None;
    }

    pub fn initiate_edit_state(&mut self) {
        if let Some(session_file) = &self.session_file {
            let entry = if let Some(_) = session_file.as_any().downcast_ref::<DefaultSessionFile>()
            {
                SessionEntry::Set(SetEntry::StartSet)
            } else {
                SessionEntry::NonSet(NonSetEntry::Title)
            };
            self.state = Some(SessionEditState {
                entry,
                field: SetField::default(),
                buffer: None,
                show_error_warning: None,
            });
        }
    }

    pub fn reset_edit_state(&mut self) {
        self.state = None;
    }

    pub fn select_next_entry(&mut self) {
        if let (Some(edit_state), Some(session_file)) = (&mut self.state, &self.session_file) {
            edit_state.select_next_entry(session_file);
        }
    }

    pub fn select_previous_entry(&mut self) {
        if let (Some(edit_state), Some(session_file)) = (&mut self.state, &self.session_file) {
            edit_state.select_previous_entry(session_file);
        }
    }

    pub fn toggle_set_edit_field(&mut self) {
        if let Some(state) = &mut self.state {
            state.toggle_set_field();
        }
    }
}
