use crate::{
    screens::{
        session_select::{ScreenState, SessionEditField, SessionEditState},
        timer::ui::readable_duration,
    },
    session::{Session, set::Set, time_period::TimePeriod},
};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{List, ListItem, ListState, StatefulWidget, Widget},
};

const START_SET_DESCRIPTOR: &str = "Start with:";
const SETS_DESCRIPTOR: &str = "Sets:";
const END_SET_DESCRIPTOR: &str = "End with:";
const REPEAT_DESCRIPTOR: &str = "# of Repeats:";
const INTERMISSION_DESCRIPTOR: &str = "In between Sets:";
const NUMBER_OF_SETS_DESCRIPTOR: &str = "# of Sets:";
const TOTAL_DURATION_DESCRIPTOR: &str = "Session Duration:";

pub struct SessionDisplayWidget<'a> {
    title: &'a str,
    session: &'a Session,
    select_screen_state: &'a ScreenState,
}

impl<'a> SessionDisplayWidget<'a> {
    pub fn new(title: &'a str, session: &'a Session, select_screen_state: &'a ScreenState) -> Self {
        Self {
            title,
            session,
            select_screen_state,
        }
    }

    fn get_descriptor_line(&self, content: &'a str) -> Line<'_> {
        Span::styled(
            content,
            Style::default()
                .fg(Color::Gray)
                .bg(Color::Reset)
                .add_modifier(Modifier::ITALIC),
        )
        .into_left_aligned_line()
    }

    fn get_set_info_line(&self, set: &'a Set) -> Line<'_> {
        Line::from(vec![
            Span::from(set.get_name()),
            Span::from(format!("({})", readable_duration(set.get_total_duration()))),
        ])
        .left_aligned()
    }

    fn get_none_set_info_line(&self) -> Line<'_> {
        Line::from(vec![Span::from("Nothing"), Span::from("(N/A)")]).left_aligned()
    }
}

impl<'a> Widget for &SessionDisplayWidget<'a> {
    fn render(self, area: Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        // Displaying the Title of the Session
        let mut title_line = Span::styled(
            self.title.to_uppercase(),
            Style::default()
                .fg(Color::Red)
                .bg(Color::LightBlue)
                .add_modifier(Modifier::BOLD),
        )
        .into_centered_line();

        // Displaying the optional Start Set
        let start_set_descriptor = self.get_descriptor_line(START_SET_DESCRIPTOR);
        let mut start_set_info = match self.session.get_start_set() {
            Some(set) => self.get_set_info_line(set),
            None => self.get_none_set_info_line(),
        };

        // Displaying the Sets
        let sets_descriptor = self.get_descriptor_line(SETS_DESCRIPTOR);
        let sets_info = List::new(
            self.session
                .get_setblock()
                .get_sets()
                .iter()
                .map(|set| ListItem::from(self.get_set_info_line(set)))
                .collect::<Vec<ListItem>>(),
        )
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED));

        // Displaying the optional End Set
        let end_set_descriptor = self.get_descriptor_line(END_SET_DESCRIPTOR);
        let mut end_set_info = match self.session.get_end_set() {
            Some(set) => self.get_set_info_line(set),
            None => self.get_none_set_info_line(),
        };

        // Displaying the number of Repeats
        let mut repeat_info = Line::from(vec![
            Span::from(REPEAT_DESCRIPTOR),
            Span::from(self.session.get_setblock().get_repeat().to_string()),
        ]);

        // Displaying the optional Intermission
        let intermission_info_descriptor = self.get_descriptor_line(INTERMISSION_DESCRIPTOR);
        let mut intermission_set_info = match self.session.get_setblock().get_intermission() {
            Some(set) => self.get_set_info_line(set),
            None => self.get_none_set_info_line(),
        };

        // Display some summary information about the Session
        let summary_info = Line::from(vec![
            Span::from(NUMBER_OF_SETS_DESCRIPTOR),
            Span::from(self.session.get_total_amount_of_sets().to_string()),
            Span::from(TOTAL_DURATION_DESCRIPTOR),
            Span::from(readable_duration(self.session.get_total_duration())),
        ])
        .fg(Color::Gray)
        .bg(Color::Reset)
        .add_modifier(Modifier::ITALIC);

        let sections = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),
                Constraint::Length(1),
                Constraint::Length(1),
                Constraint::Length(1),
                Constraint::Length(self.session.get_setblock().get_sets().len() as u16),
                Constraint::Length(1),
                Constraint::Length(1),
                Constraint::Length(1),
                Constraint::Length(1),
                Constraint::Length(1),
                Constraint::Length(1),
            ])
            .split(area);

        if let ScreenState::SessionEdit(edit_state) = self.select_screen_state {
            // Modify line content with Buffer if we are currently editing.
            if let Some(stringbuffer) = &edit_state.buffer {
                match edit_state.field {
                    SessionEditField::Title => {
                        title_line = Span::styled(
                            stringbuffer,
                            Style::default()
                                .fg(Color::Red)
                                .bg(Color::LightBlue)
                                .add_modifier(Modifier::BOLD),
                        )
                        .into_centered_line();
                    }
                    SessionEditField::StartSet(_) => {
                        todo!();
                    }
                    SessionEditField::Set(idx, _) => {
                        todo!();
                    }
                    SessionEditField::EndSet(_) => {
                        todo!();
                    }
                    SessionEditField::Repeat => {
                        todo!();
                    }
                    SessionEditField::Intermission(_) => {
                        todo!();
                    }
                }
            }

            // Apply highlighting
            match edit_state.field {
                SessionEditField::Title => {
                    title_line =
                        title_line.patch_style(Style::default().add_modifier(Modifier::REVERSED));
                }
                SessionEditField::StartSet(_) => {
                    start_set_info = start_set_info
                        .patch_style(Style::default().add_modifier(Modifier::REVERSED));
                }
                SessionEditField::Set(_idx, _) => {}
                SessionEditField::EndSet(_) => {
                    end_set_info =
                        end_set_info.patch_style(Style::default().add_modifier(Modifier::REVERSED));
                }
                SessionEditField::Repeat => {
                    repeat_info =
                        repeat_info.patch_style(Style::default().add_modifier(Modifier::REVERSED));
                }
                SessionEditField::Intermission(_) => {
                    intermission_set_info = intermission_set_info
                        .patch_style(Style::default().add_modifier(Modifier::REVERSED));
                }
            };
        };
        let mut sets_list_state = match self.select_screen_state {
            ScreenState::SessionEdit(SessionEditState {
                field: SessionEditField::Set(idx, _),
                buffer: _,
            }) => ListState::default().with_selected(Some(*idx)),
            _ => ListState::default(),
        };

        title_line.render(sections[0], buf);
        start_set_descriptor.render(sections[1], buf);
        start_set_info.render(sections[2], buf);
        sets_descriptor.render(sections[3], buf);
        StatefulWidget::render(sets_info, sections[4], buf, &mut sets_list_state);
        end_set_descriptor.render(sections[5], buf);
        end_set_info.render(sections[6], buf);
        repeat_info.render(sections[7], buf);
        intermission_info_descriptor.render(sections[8], buf);
        intermission_set_info.render(sections[9], buf);
        summary_info.render(sections[10], buf);
    }
}
