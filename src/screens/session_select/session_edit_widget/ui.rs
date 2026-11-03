use crate::{
    screens::session_select::session_edit_widget::{
        NonSetEntry, SessionEditState, SessionEditWidget, SessionEntry, SetEntry, SetField,
    },
    session::{Session, session_title::SessionTitle, set::Set, time_period::TimePeriod},
    time::duration_display::DurationDisplay,
    ui::{popup::Popup, tab_widget::TabWidget},
};
use ratatui::{
    layout::{Constraint, Flex, Layout, Rect, Spacing},
    style::{Style, Stylize},
    symbols::merge::MergeStrategy,
    text::Line,
    widgets::{
        Block, BorderType, Borders, Cell, Padding, Paragraph, Row, StatefulWidget, Table,
        TableState, Widget,
    },
};
use unicode_segmentation::UnicodeSegmentation;

mod layout {
    pub const MINIMUM_SETS_SHOWN: u16 = 5;
    pub const TAB_LEFT_OFFSET: u16 = 1;
    pub const PREFIX_WIDTH: u16 = 2;
    pub const SET_TIME_DISPLAY_WIDTH: u16 = 5;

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
}

impl SessionEditWidget {
    fn get_title_table<'a>(session_title: &'a SessionTitle, prefix: &'a str) -> Table<'a> {
        Table::new(
            [Row::new([
                Cell::from(Line::from(prefix)),
                Cell::from(Line::from(session_title.get_title())),
            ])],
            [
                Constraint::Length(layout::PREFIX_WIDTH),
                Constraint::Fill(1),
            ],
        )
    }

    fn get_set_table_row<'a>(set: &'a Set, prefix: &'a str) -> Row<'a> {
        Row::new(vec![
            Cell::from(Line::from(prefix)),
            Cell::from(Line::from(set.get_name())),
            Cell::from(Line::from(format!("{}", DurationDisplay::from(set)))),
        ])
    }

    fn get_set_table_cell_widths() -> [Constraint; 3] {
        [
            Constraint::Length(layout::PREFIX_WIDTH),
            Constraint::Fill(1),
            Constraint::Length(layout::SET_TIME_DISPLAY_WIDTH),
        ]
    }

    fn get_set_table_prefixes<'a>(
        n_sets: usize,
        first_prefix: &'a str,
        other_prefix: &'a str,
    ) -> Vec<&'a str> {
        let mut sets_prefixes = (0..n_sets).map(|_| other_prefix).collect::<Vec<&str>>();
        sets_prefixes[0] = first_prefix;
        sets_prefixes
    }

    fn get_sets_table<'a>(sets: &'a Vec<Set>, prefixes: Vec<&'a str>) -> Table<'a> {
        Table::new(
            std::iter::zip(sets.iter(), prefixes.iter())
                .map(|(set, prefix)| Self::get_set_table_row(set, prefix)),
            Self::get_set_table_cell_widths(),
        )
    }

    fn get_non_setblock_prefixes(
        session: &Session,
        state: Option<&SessionEditState>,
    ) -> [&'static str; 4] {
        let [
            mut title_prefix,
            mut start_set_prefix,
            mut intermission_prefix,
            mut end_set_prefix,
        ] = [layout::prefix::UNSELECTED_ITEM; 4];

        if let Some(edit_state) = state {
            match &edit_state.entry {
                SessionEntry::NonSet(NonSetEntry::Title) => {
                    title_prefix = layout::prefix::SELECTED_ITEM
                }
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
                                *prefix = layout::prefix::SELECTED_ITEM;
                            }
                        }
                        None => *prefix = layout::prefix::SELECTED_ITEM,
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

    fn get_optional_set_table<'a>(opt_set: Option<&'a Set>, prefix: &'a str) -> Table<'a> {
        match opt_set {
            Some(set) => Table::new(
                [Self::get_set_table_row(set, prefix)],
                Self::get_set_table_cell_widths(),
            ),
            None => Table::new(
                [Row::new([
                    Cell::from(Line::from(prefix)),
                    Cell::from(Line::from(layout::description::ABSENT_SET)),
                ])],
                [
                    Constraint::Length(layout::PREFIX_WIDTH),
                    Constraint::Fill(1),
                ],
            ),
        }
    }

    fn get_summary_table<'a>(session: &'a Session) -> Table<'a> {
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

    fn get_repeat_table(repeat: usize) -> Table<'static> {
        let repeat_value_char_length = (repeat.checked_ilog10().unwrap_or(1) + 1) as u16;
        Table::new(
            [Row::new(vec![
                Cell::from(Line::from(format!("{} Repeat", layout::prefix::REPEAT))),
                Cell::from(Line::from(repeat.to_string())),
                Cell::from(Line::from("times")),
            ])],
            [
                Constraint::Length(layout::PREFIX_WIDTH + 7),
                Constraint::Length(repeat_value_char_length),
                Constraint::Fill(1),
            ],
        )
    }

    fn select_entry_and_field(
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

    fn get_popup_area(
        edit_state: &SessionEditState,
        title_block_area: &Rect,
        start_set_block_area: &Rect,
        sets_area: &Rect,
        repeat_area: &Rect,
        intermission_block_area: &Rect,
        end_set_block_area: &Rect,
    ) -> Rect {
        match &edit_state.entry {
            SessionEntry::NonSet(non_set_entry) => match non_set_entry {
                NonSetEntry::Title => Rect::new(
                    title_block_area.x + 3,
                    title_block_area.y + 2,
                    title_block_area.width - 6,
                    3,
                ),
                NonSetEntry::Repeat => Rect::new(repeat_area.x + 8, repeat_area.top() + 1, 8, 3),
            },
            SessionEntry::Set(set_entry) => {
                let y = match set_entry {
                    SetEntry::StartSet => start_set_block_area.y + 1,
                    SetEntry::Set(idx) => sets_area.y + (*idx as u16),
                    SetEntry::Intermission => intermission_block_area.y + 1,
                    SetEntry::EndSet => end_set_block_area.y + 1,
                } + 1;

                let (x, width) = match edit_state.field {
                    SetField::Name => (
                        start_set_block_area.x + 3,
                        start_set_block_area.width - 2 - 9,
                    ),
                    SetField::Duration => (start_set_block_area.right() - 9, 9),
                };
                Rect::new(x, y, width, 3)
            }
        }
    }

    fn get_block() -> Block<'static> {
        Block::default()
            .border_style(Style::default())
            .border_type(BorderType::Rounded)
            .borders(Borders::ALL)
            .merge_borders(MergeStrategy::Fuzzy)
            .padding(Padding::horizontal(1))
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
        let session_title = session_file.get_session_title();

        let sets_min_constraint =
            layout::MINIMUM_SETS_SHOWN.min(session.get_setblock().get_sets().len() as u16);

        let [
            margin_for_title_tab_area,
            title_block_area,
            start_set_block_area,
            setblock_block_area,
            intermission_block_area,
            end_set_block_area,
            summary_info_block_area,
        ] = Layout::vertical([
            Constraint::Length(0 + 2),
            Constraint::Length(2 + 2),
            Constraint::Length(2 + 2),
            Constraint::Min(sets_min_constraint + 3 + 2),
            Constraint::Length(2 + 2),
            Constraint::Length(1 + 2),
            Constraint::Length(1 + 2),
        ])
        .spacing(Spacing::Overlap(1))
        .flex(Flex::Start)
        .areas(area);

        let [
            title_block,
            start_set_block,
            setblock_block,
            intermission_block,
            end_set_block,
            summary_info_block,
        ] = core::array::from_fn(|_| SessionEditWidget::get_block());

        let [
            sets_area,
            _margin_sets_repeat_1,
            repeat_area,
            _margin_sets_repeat_2,
        ] = Layout::vertical([
            Constraint::Min(sets_min_constraint),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .flex(Flex::Start)
        .areas(setblock_block.inner(setblock_block_area));

        let [
            title_tab,
            start_set_tab,
            setblock_tab,
            intermission_tab,
            end_set_tab,
        ] = [
            layout::description::TITLE,
            layout::description::START_SET,
            layout::description::SETBLOCK,
            layout::description::INTERMISSION,
            layout::description::END_SET,
        ]
        .map(|tab_name| {
            TabWidget::new(tab_name)
                .offset(layout::TAB_LEFT_OFFSET)
                .border_type(BorderType::Rounded)
        });

        let [
            title_prefix,
            start_set_prefix,
            intermission_prefix,
            end_set_prefix,
        ] = SessionEditWidget::get_non_setblock_prefixes(session, self.state.as_ref());

        let sets_prefixes = SessionEditWidget::get_set_table_prefixes(
            session.get_setblock().get_sets().len(),
            layout::prefix::FIRST_SETBLOCK_SET,
            layout::prefix::OTHER_SETBLOCK_SET,
        );

        let title_table = SessionEditWidget::get_title_table(session_title, title_prefix)
            .cell_highlight_style(Style::default().reversed());
        let mut title_table_state = TableState::default();

        let start_set_table =
            SessionEditWidget::get_optional_set_table(session.get_start_set(), start_set_prefix)
                .cell_highlight_style(Style::default().reversed());
        let mut start_set_table_state = TableState::default();

        let setblock_table =
            SessionEditWidget::get_sets_table(session.get_setblock().get_sets(), sets_prefixes)
                .cell_highlight_style(Style::default().reversed());
        let mut setblock_table_state = TableState::default();

        let end_set_table =
            SessionEditWidget::get_optional_set_table(session.get_end_set(), end_set_prefix)
                .cell_highlight_style(Style::default().reversed());
        let mut end_set_table_state = TableState::default();

        let repeat_table = SessionEditWidget::get_repeat_table(session.get_setblock().get_repeat())
            .cell_highlight_style(Style::default().reversed());
        let mut repeat_table_state = TableState::default();

        let intermission_table = SessionEditWidget::get_optional_set_table(
            session.get_setblock().get_intermission(),
            intermission_prefix,
        )
        .cell_highlight_style(Style::default().reversed());
        let mut intermission_table_state = TableState::default();

        let summary_info_table = SessionEditWidget::get_summary_table(session);

        if let Some(edit_state) = &self.state {
            SessionEditWidget::select_entry_and_field(
                edit_state,
                &mut title_table_state,
                &mut start_set_table_state,
                &mut setblock_table_state,
                &mut repeat_table_state,
                &mut intermission_table_state,
                &mut end_set_table_state,
            );
        }

        StatefulWidget::render(
            title_table,
            title_block.inner(title_block_area),
            buf,
            &mut title_table_state,
        );
        title_block.render(title_block_area, buf);
        title_tab.render_from_block_area(title_block_area, buf);

        StatefulWidget::render(
            start_set_table,
            start_set_block.inner(start_set_block_area),
            buf,
            &mut start_set_table_state,
        );
        start_set_block.render(start_set_block_area, buf);
        start_set_tab.render_from_block_area(start_set_block_area, buf);

        for y_coord in sets_area.top()..repeat_area.top() {
            buf[(sets_area.left(), y_coord)].set_symbol(layout::SETBLOCK_REPEAT_LIST_LINK);
        }
        StatefulWidget::render(setblock_table, sets_area, buf, &mut setblock_table_state);
        StatefulWidget::render(repeat_table, repeat_area, buf, &mut repeat_table_state);
        setblock_block.render(setblock_block_area, buf);
        setblock_tab.render_from_block_area(setblock_block_area, buf);

        StatefulWidget::render(
            intermission_table,
            intermission_block.inner(intermission_block_area),
            buf,
            &mut intermission_table_state,
        );
        intermission_block.render(intermission_block_area, buf);
        intermission_tab.render_from_block_area(intermission_block_area, buf);

        StatefulWidget::render(
            end_set_table,
            end_set_block.inner(end_set_block_area),
            buf,
            &mut end_set_table_state,
        );
        end_set_block.render(end_set_block_area, buf);
        end_set_tab.render_from_block_area(end_set_block_area, buf);

        Widget::render(
            summary_info_table,
            summary_info_block.inner(summary_info_block_area),
            buf,
        );
        summary_info_block.render(summary_info_block_area, buf);

        if let Some(edit_state) = &self.state {
            if let Some(string_buffer) = &edit_state.buffer {
                let popup_widget = Popup::new(string_buffer);
                let popup_area = SessionEditWidget::get_popup_area(
                    edit_state,
                    &title_block_area,
                    &start_set_block_area,
                    &sets_area,
                    &repeat_area,
                    &intermission_block_area,
                    &end_set_block_area,
                );
                popup_widget.render(popup_area, buf);
            }
        }

        if !self.session_file_is_saved() {
            let unsaved_indication = layout::description::UNSAVED;
            let indication_width = unsaved_indication.graphemes(true).count() as u16;

            let unsaved_indicator_area = Rect::new(
                margin_for_title_tab_area.right() - (indication_width + 1),
                margin_for_title_tab_area.y,
                indication_width,
                1,
            );
            let unsaved_indicator =
                Paragraph::new(unsaved_indication).style(Style::default().italic());

            unsaved_indicator.render(unsaved_indicator_area, buf);
        }
    }
}

fn render_no_session(area: Rect, buf: &mut ratatui::prelude::Buffer) {
    let text = Paragraph::new("WIP").style(Style::default()).centered();
    text.render(area, buf);
}
