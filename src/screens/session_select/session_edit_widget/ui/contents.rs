use ratatui::{
    layout::Constraint,
    style::{Style, Stylize},
    symbols::merge::MergeStrategy,
    text::Line,
    widgets::{Block, BorderType, Borders, Cell, Padding, Row, Table, TableState},
};
use unicode_segmentation::UnicodeSegmentation;

use crate::{
    screens::session_select::session_edit_widget::{
        NonSetEntry, SessionEditState, SessionEditWidget, SessionEntry, SetEntry, SetField,
        ui::layout,
    },
    session::{Session, session_title::SessionTitle, set::Set, time_period::TimePeriod},
    time::duration_display::DurationDisplay,
};

pub mod description {
    pub const TITLE: &str = "Title";
    pub const START_SET: &str = "Start Set";
    pub const SETBLOCK: &str = "Sets";
    pub const INTERMISSION: &str = "In Between Sets";
    pub const END_SET: &str = "End Set";
    pub const ABSENT_SET: &str = "Nothing";
    pub const UNSAVED: &str = "*unsaved*";
}

pub mod prefix {
    pub const UNSELECTED_ITEM: &str = " •";
    pub const SELECTED_ITEM: &str = " ●";
    pub const FIRST_SETBLOCK_SET: &str = "╭─";
    pub const OTHER_SETBLOCK_SET: &str = "├─";
    pub const REPEAT: &str = "╰─";
}

pub const SETBLOCK_REPEAT_LIST_LINK: &str = "│";
pub const TRAILING_SUSPENSION: &str = "...";

impl SessionEditWidget {
    pub fn get_title_table<'a>(
        session_title: &'a SessionTitle,
        prefix: &'a str,
        row_width: u16,
    ) -> Table<'a> {
        let minimum_width = (row_width - layout::spacing::PREFIX_WIDTH - 1) as usize;

        let title = session_title.get_title();
        let title = if title.graphemes(true).count() < minimum_width {
            title.to_string()
        } else {
            title[..minimum_width - TRAILING_SUSPENSION.graphemes(true).count()].to_string()
                + TRAILING_SUSPENSION
        };

        Table::new(
            [Row::new([
                Cell::from(Line::from(prefix)),
                Cell::from(Line::from(title)),
            ])],
            [
                Constraint::Length(layout::spacing::PREFIX_WIDTH),
                Constraint::Fill(1),
            ],
        )
        .cell_highlight_style(Style::default().reversed())
    }

    fn get_set_table_row<'a>(set: &'a Set, prefix: &'a str, row_width: u16) -> Row<'a> {
        let minimum_width = (row_width
            - layout::spacing::PREFIX_WIDTH
            - layout::spacing::SET_TIME_DISPLAY_WIDTH
            - 2) as usize;

        let set_name = set.get_name();
        let set_name = if set_name.graphemes(true).count() < minimum_width {
            set_name.to_string()
        } else {
            set_name[..minimum_width - TRAILING_SUSPENSION.graphemes(true).count()].to_string()
                + TRAILING_SUSPENSION
        };

        Row::new(vec![
            Cell::from(Line::from(prefix)),
            Cell::from(Line::from(set_name)),
            Cell::from(Line::from(format!("{}", DurationDisplay::from(set)))),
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
    ) -> Table<'a> {
        Table::new(
            std::iter::zip(sets.iter(), prefixes.iter())
                .map(|(set, prefix)| Self::get_set_table_row(set, prefix, row_width)),
            [
                Constraint::Length(layout::spacing::PREFIX_WIDTH),
                Constraint::Fill(1),
                Constraint::Length(layout::spacing::SET_TIME_DISPLAY_WIDTH),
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
    ) -> Table<'a> {
        let table = match opt_set {
            Some(set) => Table::new(
                [Self::get_set_table_row(set, prefix, row_width)],
                [
                    Constraint::Length(layout::spacing::PREFIX_WIDTH),
                    Constraint::Fill(1),
                    Constraint::Length(layout::spacing::SET_TIME_DISPLAY_WIDTH),
                ],
            ),
            None => Table::new(
                [Row::new([
                    Cell::from(Line::from(prefix)),
                    Cell::from(Line::from(description::ABSENT_SET)),
                ])],
                [
                    Constraint::Length(layout::spacing::PREFIX_WIDTH),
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
            [Constraint::Percentage(50), Constraint::Percentage(50)],
        )
    }

    pub fn get_repeat_table(repeat: usize) -> Table<'static> {
        let repeat_value_char_length = (repeat.checked_ilog10().unwrap_or(1) + 1) as u16;
        Table::new(
            [Row::new(vec![
                Cell::from(Line::from(format!("{} Repeat", prefix::REPEAT))),
                Cell::from(Line::from(repeat.to_string())),
                Cell::from(Line::from("times")),
            ])],
            [
                Constraint::Length(layout::spacing::PREFIX_WIDTH + 7),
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
                col_idx = 1;
                repeat_table_state
            }
            SessionEntry::Set(SetEntry::Intermission) => intermission_table_state,
            SessionEntry::Set(SetEntry::EndSet) => end_set_table_state,
        };

        table.select_cell(Some((row_idx, col_idx)));
    }

    pub fn get_block() -> Block<'static> {
        Block::default()
            .border_style(Style::default())
            .border_type(BorderType::Rounded)
            .borders(Borders::ALL)
            .merge_borders(MergeStrategy::Fuzzy)
            .padding(Padding::horizontal(
                layout::spacing::BLOCK_HORIZONTAL_PADDING,
            ))
    }
}
