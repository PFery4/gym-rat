use crate::{
    screens::session_select::session_edit_widget::{
        ErrorWarning, NonSetEntry, SessionEditWidget, SessionEntry, SetEntry, SetField,
    },
    session::{set::Set, time_period::TimePeriod},
    time::{hhmmss::HhMmSs, mmss::MmSs},
};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Text},
    widgets::{
        Block, Borders, Cell, Clear, Paragraph, Row, StatefulWidget, Table, TableState, Widget,
    },
};

const DEFAULT_TITLE: &str = "";

const DESCRIPTION_START_SET: &str = "Start with:";
const DESCRIPTION_SETBLOCK: &str = "Sets:";
const DESCRIPTION_END_SET: &str = "End with:";
const DESCRIPTION_REPEAT: &str = "# of Repeats:";
const DESCRIPTION_INTERMISSION: &str = "In between Sets:";
const DESCRIPTION_NUMBER_OF_SETS: &str = "# of Sets:";
const DESCRIPTION_TOTAL_DURATION: &str = "Session Duration:";

const COLOR_BG: Color = Color::Black;
const COLOR_FG: Color = Color::Reset;
const COLOR_FG_DESCRIPTION_LINE: Color = Color::Gray;

impl SessionEditWidget {
    fn get_ui_title(&self) -> String {
        self.session_file
            .as_ref()
            .map(|file| file.get_session_title().get_title())
            .unwrap_or(DEFAULT_TITLE)
            .to_string()
    }

    fn get_set_cell_widths(&self) -> [Constraint; 2] {
        [Constraint::Fill(1), Constraint::Length(7)]
    }

    fn get_description_style(&self) -> Style {
        Style::default()
            .fg(COLOR_FG_DESCRIPTION_LINE)
            .bg(COLOR_BG)
            .add_modifier(Modifier::ITALIC)
    }

    fn get_editable_field_style(&self) -> Style {
        Style::default().fg(COLOR_FG).bg(COLOR_BG)
    }

    fn get_set_fields<'a>(&self, opt_set: Option<&'a Set>) -> (&'a str, String) {
        match opt_set {
            Some(set) => (set.get_name(), format!("({})", MmSs::from(set))),
            None => ("Nothing", String::default()),
        }
    }
}

impl Widget for &SessionEditWidget {
    fn render(self, area: Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let Some(session_file) = self.session_file.as_ref() else {
            render_no_session(area, buf);
            return ();
        };
        let session = session_file.get_session();

        let mut title_info = self.get_ui_title();
        let mut start_set_info = self.get_set_fields(session.get_start_set());
        let mut setblock_info = session
            .get_setblock()
            .get_sets()
            .iter()
            .map(|set| self.get_set_fields(Some(set)))
            .collect::<Vec<_>>();
        let mut end_set_info = self.get_set_fields(session.get_end_set());
        let binding_repeat = session.get_setblock().get_repeat().to_string();
        let mut repeat_info = binding_repeat.as_str();
        let mut intermission_info = self.get_set_fields(session.get_setblock().get_intermission());

        if let Some(edit_state) = &self.state {
            if let Some(stringbuffer) = &edit_state.buffer {
                match (&edit_state.entry, &edit_state.field) {
                    (SessionEntry::NonSet(NonSetEntry::Title), _) => {
                        title_info = stringbuffer.clone();
                    }
                    (SessionEntry::Set(SetEntry::StartSet), SetField::Name) => {
                        start_set_info.0 = stringbuffer;
                    }
                    (SessionEntry::Set(SetEntry::StartSet), SetField::Duration) => {
                        start_set_info.1 = stringbuffer.to_string();
                    }
                    (SessionEntry::Set(SetEntry::Set(idx)), SetField::Name) => {
                        setblock_info[*idx].0 = stringbuffer;
                    }
                    (SessionEntry::Set(SetEntry::Set(idx)), SetField::Duration) => {
                        setblock_info[*idx].1 = stringbuffer.to_string();
                    }
                    (SessionEntry::Set(SetEntry::EndSet), SetField::Name) => {
                        end_set_info.0 = stringbuffer;
                    }
                    (SessionEntry::Set(SetEntry::EndSet), SetField::Duration) => {
                        end_set_info.1 = stringbuffer.to_string();
                    }
                    (SessionEntry::NonSet(NonSetEntry::Repeat), _) => repeat_info = stringbuffer,
                    (SessionEntry::Set(SetEntry::Intermission), SetField::Name) => {
                        intermission_info.0 = stringbuffer
                    }
                    (SessionEntry::Set(SetEntry::Intermission), SetField::Duration) => {
                        intermission_info.1 = stringbuffer.to_string()
                    }
                }
            }
        }

        let title_line = Line::from(title_info).style(self.get_editable_field_style());
        let mut title_text = Text::from(title_line);

        let start_set_row = Row::new([start_set_info.0, &start_set_info.1]);
        let start_set_table = Table::new([start_set_row], self.get_set_cell_widths())
            .header(Row::new([DESCRIPTION_START_SET]).style(self.get_description_style()))
            .cell_highlight_style(Style::default().add_modifier(Modifier::REVERSED));
        let mut start_set_table_state = TableState::default();

        let setblock_rows = setblock_info
            .iter()
            .map(|couple| Row::new([couple.0, &couple.1]))
            .collect::<Vec<_>>();
        let setblock_table = Table::new(setblock_rows, self.get_set_cell_widths())
            .header(Row::new([DESCRIPTION_SETBLOCK]).style(self.get_description_style()))
            .cell_highlight_style(Style::default().add_modifier(Modifier::REVERSED));
        let mut setblock_table_state = TableState::default();

        let end_set_row = Row::new([end_set_info.0, &end_set_info.1]);
        let end_set_table = Table::new([end_set_row], self.get_set_cell_widths())
            .header(Row::new([DESCRIPTION_END_SET]).style(self.get_description_style()))
            .cell_highlight_style(Style::default().add_modifier(Modifier::REVERSED));
        let mut end_set_table_state = TableState::default();

        let repeat_row = Row::new([
            Cell::new(DESCRIPTION_REPEAT).style(self.get_description_style()),
            Cell::new(repeat_info),
        ]);
        let repeat_table = Table::new(
            [repeat_row],
            [
                Constraint::Length(DESCRIPTION_REPEAT.chars().count() as u16),
                Constraint::Min(3),
            ],
        )
        .cell_highlight_style(Style::default().add_modifier(Modifier::REVERSED));
        let mut repeat_table_state = TableState::default();

        let intermission_row = Row::new([intermission_info.0, &intermission_info.1]);
        let intermission_table = Table::new([intermission_row], self.get_set_cell_widths())
            .header(Row::new([DESCRIPTION_INTERMISSION]).style(self.get_description_style()))
            .cell_highlight_style(Style::default().add_modifier(Modifier::REVERSED));
        let mut intermission_table_state = TableState::default();

        let summary_info_row = Row::new(vec![
            format!(
                "{} {}",
                DESCRIPTION_NUMBER_OF_SETS,
                session.get_total_amount_of_sets()
            ),
            format!(
                "{} ({})",
                DESCRIPTION_TOTAL_DURATION,
                HhMmSs::try_from(session.get_total_duration())
                    .map(|hhmmss| hhmmss.to_string())
                    .unwrap_or("99:59:59+".to_string()),
            ),
        ]);
        let summary_info_table = Table::new(
            [summary_info_row],
            [Constraint::Percentage(50), Constraint::Percentage(50)],
        )
        .style(self.get_description_style());

        if let Some(edit_state) = &self.state {
            match (&edit_state.entry, &edit_state.field) {
                (SessionEntry::NonSet(NonSetEntry::Title), _) => {
                    title_text =
                        title_text.patch_style(Style::default().add_modifier(Modifier::REVERSED));
                }
                (SessionEntry::Set(SetEntry::StartSet), SetField::Name) => {
                    start_set_table_state.select_cell(Some((0, 0)));
                }
                (SessionEntry::Set(SetEntry::StartSet), SetField::Duration) => {
                    start_set_table_state.select_cell(Some((0, 1)));
                }
                (SessionEntry::Set(SetEntry::Set(idx)), SetField::Name) => {
                    setblock_table_state.select_cell(Some((*idx, 0)));
                }
                (SessionEntry::Set(SetEntry::Set(idx)), SetField::Duration) => {
                    setblock_table_state.select_cell(Some((*idx, 1)));
                }
                (SessionEntry::Set(SetEntry::EndSet), SetField::Name) => {
                    end_set_table_state.select_cell(Some((0, 0)));
                }
                (SessionEntry::Set(SetEntry::EndSet), SetField::Duration) => {
                    end_set_table_state.select_cell(Some((0, 1)));
                }
                (SessionEntry::NonSet(NonSetEntry::Repeat), _) => {
                    repeat_table_state.select_cell(Some((0, 1)));
                }
                (SessionEntry::Set(SetEntry::Intermission), SetField::Name) => {
                    intermission_table_state.select_cell(Some((0, 0)));
                }
                (SessionEntry::Set(SetEntry::Intermission), SetField::Duration) => {
                    intermission_table_state.select_cell(Some((0, 1)));
                }
            }
        }

        let sections = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),
                Constraint::Length(2),
                Constraint::Length(session.get_setblock().get_sets().len() as u16 + 1),
                Constraint::Length(2),
                Constraint::Length(1),
                Constraint::Length(2),
                Constraint::Length(1),
            ])
            .split(area);

        title_text.render(sections[0], buf);
        StatefulWidget::render(
            start_set_table,
            sections[1],
            buf,
            &mut start_set_table_state,
        );
        StatefulWidget::render(setblock_table, sections[2], buf, &mut setblock_table_state);
        StatefulWidget::render(end_set_table, sections[3], buf, &mut end_set_table_state);
        StatefulWidget::render(repeat_table, sections[4], buf, &mut repeat_table_state);
        StatefulWidget::render(
            intermission_table,
            sections[5],
            buf,
            &mut intermission_table_state,
        );
        Widget::render(summary_info_table, sections[6], buf);

        if let Some(error_warning) = &self.show_error_warning {
            let popup_block = Block::default()
                .borders(Borders::NONE)
                .style(Style::default());

            let (popup_text, location_idx) = match error_warning {
                ErrorWarning::RepeatError => {
                    ("Incorrect input\n(repeat should be a number)", 5_usize)
                }
                ErrorWarning::DurationError => {
                    (
                        "Incorrect input\n(duration should be a number of seconds)",
                        0, // TODO: properly place the warning within the widget
                    )
                }
            };

            let popup_par = Paragraph::new(Text::styled(popup_text, Style::default()))
                .block(popup_block)
                .fg(Color::Red)
                .bg(Color::LightBlue);

            let popup_area = Rect::new(
                sections[location_idx].x + 2,
                sections[location_idx].y,
                50,
                2,
            );

            Clear.render(popup_area, buf);
            popup_par.render(popup_area, buf);
        }
    }
}

fn render_no_session(area: Rect, buf: &mut ratatui::prelude::Buffer) {
    let text = Paragraph::new("WIP").style(Style::default()).centered();
    text.render(area, buf);
}
