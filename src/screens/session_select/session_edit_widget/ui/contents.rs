use ratatui::{
    layout::Constraint,
    style::{Style, Stylize},
    text::Line,
    widgets::{Cell, Row, Table, TableState},
};

use crate::{
    screens::session_select::session_edit_widget::{
        NonSetEntry, SessionEditState, SessionEditWidget, SessionEntry, SetEntry, SetField,
        ui::layout,
    },
    session::{Session, session_title::SessionTitle, set::Set, time_period::TimePeriod},
    time::duration_display::DurationDisplay,
    ui,
};

pub mod description {
    pub const TITLE: &str = "Title";
    pub const START_SET: &str = "Start Set";
    pub const SETBLOCK: &str = "Sets";
    pub const INTERMISSION: &str = "In Between Sets";
    pub const END_SET: &str = "End Set";
    pub const ABSENT_SET: &str = "Nothing";
    pub const UNSAVED: &str = "*unsaved*";
    pub const REPEAT_PREAMBLE: &str = "Repeat";
    pub const REPEAT_POSTAMBLE: &str = "times";
}

pub mod prefix {
    pub const UNSELECTED_ITEM: &str = "╶─";
    pub const SELECTED_ITEM: &str = "╺━";
    pub const FIRST_SETBLOCK_SET: &str = "╭─";
    pub const OTHER_SETBLOCK_SET: &str = "├─";
    pub const REPEAT: &str = "╰─";
}

pub const SETBLOCK_REPEAT_LIST_LINK: &str = "│";

impl SessionEditWidget {
    pub fn get_title_table<'a>(
        session_title: &'a SessionTitle,
        prefix: &'a str,
        row_width: u16,
        text_style: Style,
        prefix_style: Style,
    ) -> Table<'a> {
        Table::new(
            [Row::new([
                Cell::from(Line::from(prefix)).style(prefix_style),
                Cell::from(Line::from(ui::trim_to_character_limit(
                    session_title.get_title(),
                    (row_width - layout::PREFIX_WIDTH - 1) as usize,
                )))
                .style(text_style),
            ])],
            [
                Constraint::Length(layout::PREFIX_WIDTH),
                Constraint::Fill(1),
            ],
        )
        .cell_highlight_style(text_style.reversed())
    }

    fn get_set_table_row<'a>(
        set: &'a Set,
        prefix: &'a str,
        row_width: u16,
        text_style: Style,
        prefix_style: Style,
    ) -> Row<'a> {
        Row::new(vec![
            Cell::from(Line::from(prefix)).style(prefix_style),
            Cell::from(Line::from(ui::trim_to_character_limit(
                set.get_name(),
                (row_width - layout::PREFIX_WIDTH - layout::SET_TIME_DISPLAY_WIDTH - 2) as usize,
            )))
            .style(text_style),
            Cell::from(Line::from(format!("{}", DurationDisplay::from(set)))).style(text_style),
        ])
    }

    pub fn get_set_table_prefixes<'a>(
        n_sets: usize,
        first_prefix: &'a str,
        other_prefix: &'a str,
    ) -> Vec<&'a str> {
        let mut sets_prefixes = (0..n_sets).map(|_| other_prefix).collect::<Vec<&str>>();
        sets_prefixes[0] = first_prefix;
        sets_prefixes
    }

    pub fn get_sets_table<'a>(
        sets: &'a Vec<Set>,
        prefixes: Vec<&'a str>,
        row_width: u16,
        text_style: Style,
        prefix_style: Style,
    ) -> Table<'a> {
        Table::new(
            std::iter::zip(sets.iter(), prefixes.iter()).map(|(set, prefix)| {
                Self::get_set_table_row(set, prefix, row_width, text_style, prefix_style)
            }),
            [
                Constraint::Length(layout::PREFIX_WIDTH),
                Constraint::Fill(1),
                Constraint::Length(layout::SET_TIME_DISPLAY_WIDTH),
            ],
        )
        .cell_highlight_style(Style::default().reversed())
    }

    pub fn get_non_setblock_prefixes(
        session: &Session,
        state: Option<&SessionEditState>,
    ) -> [&'static str; 4] {
        let [
            mut title_prefix,
            mut start_set_prefix,
            mut intermission_prefix,
            mut end_set_prefix,
        ] = [prefix::UNSELECTED_ITEM; 4];

        if let Some(edit_state) = state {
            match &edit_state.entry {
                SessionEntry::NonSet(NonSetEntry::Title) => title_prefix = prefix::SELECTED_ITEM,
                SessionEntry::Set(set_entry) => {
                    let (opt_set, prefix) = match set_entry {
                        SetEntry::StartSet => (session.get_start_set(), &mut start_set_prefix),
                        SetEntry::Set(_) => (None, &mut ""),
                        SetEntry::Intermission => (
                            session.get_setblock().get_intermission(),
                            &mut intermission_prefix,
                        ),
                        SetEntry::EndSet => (session.get_end_set(), &mut end_set_prefix),
                    };
                    match opt_set {
                        Some(_set) => {
                            if let SetField::Name = edit_state.field {
                                *prefix = prefix::SELECTED_ITEM;
                            }
                        }
                        None => *prefix = prefix::SELECTED_ITEM,
                    }
                }
                _ => {}
            }
        }

        [
            title_prefix,
            start_set_prefix,
            intermission_prefix,
            end_set_prefix,
        ]
    }

    pub fn get_optional_set_table<'a>(
        opt_set: Option<&'a Set>,
        prefix: &'a str,
        row_width: u16,
        text_style: Style,
        prefix_style: Style,
    ) -> Table<'a> {
        let table = match opt_set {
            Some(set) => Table::new(
                [Self::get_set_table_row(
                    set,
                    prefix,
                    row_width,
                    text_style,
                    prefix_style,
                )],
                [
                    Constraint::Length(layout::PREFIX_WIDTH),
                    Constraint::Fill(1),
                    Constraint::Length(layout::SET_TIME_DISPLAY_WIDTH),
                ],
            ),
            None => Table::new(
                [Row::new([
                    Cell::from(Line::from(prefix)).style(prefix_style),
                    Cell::from(Line::from(description::ABSENT_SET)).style(text_style),
                ])],
                [
                    Constraint::Length(layout::PREFIX_WIDTH),
                    Constraint::Fill(1),
                ],
            ),
        };

        table.cell_highlight_style(Style::default().reversed())
    }

    pub fn get_summary_table<'a>(session: &'a Session) -> Table<'a> {
        Table::new(
            [Row::new(vec![
                Cell::from(Line::from(format!(
                    "{} sets",
                    session.get_total_amount_of_sets(false)
                ))),
                Cell::from(
                    Line::from(format!(
                        "Total Duration ({})",
                        DurationDisplay::from(session.get_total_duration())
                    ))
                    .right_aligned(),
                ),
            ])
            .italic()],
            [Constraint::Min(10), Constraint::Min(30)],
        )
    }

    pub fn get_repeat_table(
        repeat: usize,
        text_style: Style,
        prefix_style: Style,
    ) -> Table<'static> {
        let repeat_value_char_length = (repeat.checked_ilog10().unwrap_or(1) + 1) as u16;
        Table::new(
            [Row::new(vec![
                Cell::from(Line::from(prefix::REPEAT)).style(prefix_style),
                Cell::from(Line::from(description::REPEAT_PREAMBLE)).style(text_style),
                Cell::from(Line::from(repeat.to_string())).style(text_style),
                Cell::from(Line::from(description::REPEAT_POSTAMBLE)).style(text_style),
            ])],
            [
                Constraint::Length(layout::PREFIX_WIDTH),
                Constraint::Length(layout::REPEAT_PREAMBLE_WIDTH),
                Constraint::Length(repeat_value_char_length),
                Constraint::Fill(1),
            ],
        )
        .cell_highlight_style(Style::default().reversed())
    }

    pub fn select_entry_and_field(
        edit_state: &SessionEditState,
        title_table_state: &mut TableState,
        start_set_table_state: &mut TableState,
        setblock_table_state: &mut TableState,
        repeat_table_state: &mut TableState,
        intermission_table_state: &mut TableState,
        end_set_table_state: &mut TableState,
    ) {
        let mut col_idx = match edit_state.field {
            SetField::Name => 1_usize,
            SetField::Duration => 2_usize,
        };

        let mut row_idx = 0_usize;

        let table = match edit_state.entry {
            SessionEntry::NonSet(NonSetEntry::Title) => {
                col_idx = 1;
                title_table_state
            }
            SessionEntry::Set(SetEntry::StartSet) => start_set_table_state,
            SessionEntry::Set(SetEntry::Set(idx)) => {
                row_idx = idx;
                setblock_table_state
            }
            SessionEntry::NonSet(NonSetEntry::Repeat) => {
                col_idx = 2;
                repeat_table_state
            }
            SessionEntry::Set(SetEntry::Intermission) => intermission_table_state,
            SessionEntry::Set(SetEntry::EndSet) => end_set_table_state,
        };

        table.select_cell(Some((row_idx, col_idx)));
    }
}
