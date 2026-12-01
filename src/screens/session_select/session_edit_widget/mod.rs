use tokio::time::Instant;

use crate::{
    config::app_config::AppConfig,
    session::{default_session_file::DefaultSessionFile, session_file_handler::HandleSessionFile},
    ui::colour_scheme::ColourScheme,
};

pub mod event_handling;
pub mod ui;

#[derive(Debug, Default)]
enum SetField {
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
enum SetEntry {
    StartSet,
    EndSet,
    Intermission,
}

#[derive(Debug, Default)]
enum NonSetEntry {
    #[default]
    Title,
    SetName(usize),
    SetDuration,
    Repeat,
}

#[derive(Debug)]
enum SessionEntry {
    Set(SetEntry),
    NonSet(NonSetEntry),
}

impl SessionEntry {
    fn next(&self, session_file: &Box<dyn HandleSessionFile>) -> Self {
        match self {
            Self::NonSet(NonSetEntry::Title) => Self::Set(SetEntry::StartSet),
            Self::Set(SetEntry::StartSet) => Self::NonSet(NonSetEntry::SetName(0)),
            Self::NonSet(NonSetEntry::SetName(idx)) => {
                if *idx
                    == session_file
                        .get_session()
                        .get_setblock()
                        .get_set_names()
                        .len()
                        - 1
                {
                    Self::NonSet(NonSetEntry::SetDuration)
                } else {
                    Self::NonSet(NonSetEntry::SetName(idx + 1))
                }
            }
            Self::NonSet(NonSetEntry::SetDuration) => Self::NonSet(NonSetEntry::Repeat),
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
            Self::NonSet(NonSetEntry::SetName(idx)) => {
                if *idx == 0 {
                    Self::Set(SetEntry::StartSet)
                } else {
                    Self::NonSet(NonSetEntry::SetName(idx - 1))
                }
            }
            Self::NonSet(NonSetEntry::SetDuration) => Self::NonSet(NonSetEntry::SetName(
                session_file
                    .get_session()
                    .get_setblock()
                    .get_set_names()
                    .len()
                    - 1,
            )),
            Self::NonSet(NonSetEntry::Repeat) => Self::NonSet(NonSetEntry::SetDuration),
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
}

impl SessionEditState {
    fn select_next_entry(&mut self, session_file: &Box<dyn HandleSessionFile>) {
        self.entry = self.entry.next(session_file);
    }

    fn select_previous_entry(&mut self, session_file: &Box<dyn HandleSessionFile>) {
        self.entry = self.entry.prev(session_file);
    }

    fn toggle_set_field(&mut self) {
        self.field = self.field.toggle();
    }
}

#[derive(Debug)]
pub enum ErrorWarning {
    NoSetsError,
    RepeatError,
    DurationError,
}

#[derive(Debug)]
pub struct SessionEditWidget<'a> {
    app_config: &'a AppConfig,
    session_file: Option<Box<dyn HandleSessionFile>>,
    state: Option<SessionEditState>,
    error_warning: Option<(ErrorWarning, Instant)>,
    colour_scheme: ColourScheme,
}

impl<'a> SessionEditWidget<'a> {
    pub fn new(app_config: &'a AppConfig, colour_scheme: &ColourScheme) -> Self {
        Self {
            app_config,
            session_file: None,
            state: None,
            error_warning: None,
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
            });
        }
    }

    pub fn reset_edit_state(&mut self) {
        self.state = None;
    }

    pub fn tick(&mut self) {
        if let Some((_, error_time)) = &self.error_warning
            && Instant::now() > *error_time + self.app_config.error_msg_duration
        {
            self.error_warning = None;
        }
    }
}
