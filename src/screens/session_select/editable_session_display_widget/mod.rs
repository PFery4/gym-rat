use crate::{
    screens::timer::ui::readable_duration,
    session::{Session, set::Set, time_period::TimePeriod},
};
use color_eyre::eyre;
use ratatui::{
    style::{Color, Modifier, Style},
    text::{Line, Span},
};

pub mod event_handling;
pub mod ui;

#[derive(Debug)]
pub enum SetEditField {
    Name,
    Duration,
}

#[derive(Debug)]
pub enum SessionEditField {
    Title,
    StartSet(SetEditField),
    Set(usize, SetEditField),
    EndSet(SetEditField),
    Repeat,
    Intermission(SetEditField),
}

#[derive(Debug)]
pub struct SessionEditState {
    field: SessionEditField,
    buffer: Option<String>,
}

impl Default for SessionEditState {
    fn default() -> Self {
        Self {
            field: SessionEditField::Title,
            buffer: None,
        }
    }
}

#[derive(Debug)]
pub struct SessionDisplayWidget {
    title: String,
    session: Session,
    state: Option<SessionEditState>,
    set_edit_field: SetEditField,
}

impl SessionDisplayWidget {
    pub fn new(title: &str, session: Session, state: Option<SessionEditState>) -> Self {
        Self {
            title: title.to_string(),
            session,
            state,
            set_edit_field: SetEditField::Name
        }
    }

    pub fn get_session(&self) -> &Session {
        &self.session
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

    fn get_descriptor_line(&self, content: &str) -> Line<'_> {
        Span::styled(
            content.to_string(),
            Style::default()
                .fg(Color::Gray)
                .bg(Color::Reset)
                .add_modifier(Modifier::ITALIC),
        )
        .into_left_aligned_line()
    }

    fn get_set_info_line(&self, set: &Set) -> Line<'_> {
        Line::from(vec![
            Span::from(set.get_name().to_string()),
            Span::from(format!("({})", readable_duration(set.get_total_duration()))),
        ])
        .left_aligned()
    }

    fn get_none_set_info_line(&self) -> Line<'_> {
        Line::from(vec![Span::from("Nothing"), Span::from("(N/A)")]).left_aligned()
    }

    pub fn initiate_edit_state(&mut self) {
        self.state = Some(SessionEditState::default());
    }

    pub fn reset_edit_state(&mut self) {
        self.state = None;
    }

    pub fn cycle_edit_field_next(&mut self) -> eyre::Result<()> {
        let Some(edit_state) = &mut self.state else {
            return Err(eyre::eyre!(
                "self.state should be Some(SessionEditState{{ ... }})."
            ));
        };
        match edit_state.field {
            SessionEditField::Title => {
                edit_state.field = SessionEditField::StartSet(SetEditField::Name);
            }
            SessionEditField::StartSet(_) => {
                edit_state.field = SessionEditField::Set(0, SetEditField::Name);
            }
            SessionEditField::Set(idx, _) => {
                if idx == self.session.get_setblock().get_sets().len() - 1 {
                    edit_state.field = SessionEditField::EndSet(SetEditField::Name);
                } else {
                    edit_state.field = SessionEditField::Set(idx + 1, SetEditField::Name);
                }
            }
            SessionEditField::EndSet(_) => {
                edit_state.field = SessionEditField::Repeat;
            }
            SessionEditField::Repeat => {
                edit_state.field = SessionEditField::Intermission(SetEditField::Name);
            }
            SessionEditField::Intermission(_) => {
                edit_state.field = SessionEditField::Title;
            }
        }
        Ok(())
    }

    pub fn cycle_edit_field_previous(&mut self) -> eyre::Result<()> {
        let Some(edit_state) = &mut self.state else {
            return Err(eyre::eyre!(
                "self.state should be Some(SessionEditState{{ ... }})."
            ));
        };
        match edit_state.field {
            SessionEditField::Title => {
                edit_state.field = SessionEditField::Intermission(SetEditField::Name);
            }
            SessionEditField::StartSet(_) => {
                edit_state.field = SessionEditField::Title;
            }
            SessionEditField::Set(idx, _) => {
                if idx == 0 {
                    edit_state.field = SessionEditField::StartSet(SetEditField::Name);
                } else {
                    edit_state.field = SessionEditField::Set(idx - 1, SetEditField::Name);
                }
            }
            SessionEditField::EndSet(_) => {
                edit_state.field = SessionEditField::Set(
                    self.session.get_setblock().get_sets().len() - 1,
                    SetEditField::Name,
                );
            }
            SessionEditField::Repeat => {
                edit_state.field = SessionEditField::EndSet(SetEditField::Name);
            }
            SessionEditField::Intermission(_) => {
                edit_state.field = SessionEditField::Repeat;
            }
        }
        Ok(())
    }

    pub fn toggle_set_edit_field(&mut self) {
        match self.set_edit_field {
            SetEditField::Name => {self.set_edit_field = SetEditField::Duration},
            SetEditField::Duration => {self.set_edit_field = SetEditField::Name},
        };
    }

}
