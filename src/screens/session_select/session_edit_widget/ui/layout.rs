use std::cmp;

use ratatui::layout::{Constraint, Flex, Layout, Margin, Rect, Size, Spacing};

use crate::{
    screens::session_select::session_edit_widget::{
        NonSetEntry, SessionEditState, SessionEditWidget, SessionEntry, SetEntry, SetField,
    },
    session::Session,
};

pub mod spacing {
    pub const BLOCK_HORIZONTAL_PADDING: u16 = 1;
    pub const BLOCK_OVERLAP_HEIGHT: u16 = 1;

    pub const TAB_HEIGHT: u16 = 1;
    pub const TAB_LEFT_OFFSET: u16 = 1;

    pub const PREFIX_WIDTH: u16 = 2;

    pub const ENTRY_LINE_HEIGHT: u16 = 1;

    pub const SET_TIME_DISPLAY_WIDTH: u16 = 5;

    pub const MARGIN_BLOCK_HEIGHT: u16 = 2 * BLOCK_OVERLAP_HEIGHT;
    pub const LINE_BLOCK_HEIGHT: u16 = ENTRY_LINE_HEIGHT + 2 * BLOCK_OVERLAP_HEIGHT;
    pub const LINE_ABOVE_TAB_BLOCK_HEIGHT: u16 = LINE_BLOCK_HEIGHT + TAB_HEIGHT;
    pub const SETBLOCK_MINUS_SETLIST_HEIGHT: u16 =
        2 * ENTRY_LINE_HEIGHT + TAB_HEIGHT + 2 * BLOCK_OVERLAP_HEIGHT;

    pub const MINIMUM_WIDGET_HEIGHT: u16 = 7 * BLOCK_OVERLAP_HEIGHT
        + 5 * (TAB_HEIGHT + ENTRY_LINE_HEIGHT)
        + super::MINIMUM_SETS_SHOWN
        + 2 * ENTRY_LINE_HEIGHT;
}

pub const MINIMUM_SETS_SHOWN: u16 = 5;

impl SessionEditWidget {
    pub fn get_layout_areas(area: Rect, session: &Session) -> [Rect; 14] {
        let sets_min_constraint =
            MINIMUM_SETS_SHOWN.min(session.get_setblock().get_sets().len() as u16);

        let [
            margin_for_title_tab_area,
            title_block_area,
            start_set_block_area,
            setblock_block_area,
            intermission_block_area,
            end_set_block_area,
            summary_info_block_area,
        ] = Layout::vertical([
            Constraint::Length(spacing::MARGIN_BLOCK_HEIGHT),
            Constraint::Length(spacing::LINE_ABOVE_TAB_BLOCK_HEIGHT),
            Constraint::Length(spacing::LINE_ABOVE_TAB_BLOCK_HEIGHT),
            Constraint::Min(sets_min_constraint + spacing::SETBLOCK_MINUS_SETLIST_HEIGHT),
            Constraint::Length(spacing::LINE_ABOVE_TAB_BLOCK_HEIGHT),
            Constraint::Length(spacing::LINE_BLOCK_HEIGHT),
            Constraint::Length(spacing::LINE_BLOCK_HEIGHT),
        ])
        .spacing(Spacing::Overlap(1))
        .flex(Flex::Start)
        .areas(area);

        let [
            title_area,
            start_set_area,
            intermission_area,
            end_set_area,
            summary_info_area,
        ] = [
            &title_block_area,
            &start_set_block_area,
            &intermission_block_area,
            &end_set_block_area,
            &summary_info_block_area,
        ]
        .map(|block_area| block_area.inner(Margin::new(spacing::BLOCK_HORIZONTAL_PADDING + 1, 1)))
        .map(|block_area| block_area.resize(Size::new(block_area.width, 1)));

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
        .areas(setblock_block_area.inner(Margin::new(spacing::BLOCK_HORIZONTAL_PADDING + 1, 1)));

        [
            margin_for_title_tab_area,
            title_block_area,
            title_area,
            start_set_block_area,
            start_set_area,
            setblock_block_area,
            sets_area,
            repeat_area,
            intermission_block_area,
            intermission_area,
            end_set_block_area,
            end_set_area,
            summary_info_block_area,
            summary_info_area,
        ]
    }

    pub fn get_popup_area(
        edit_state: &SessionEditState,
        content_areas: [&Rect; 6],
        buffer_text_width: u16,
    ) -> [Rect; 2] {
        let [
            title_area,
            start_set_area,
            sets_area,
            repeat_area,
            intermission_area,
            end_set_area,
        ] = content_areas;

        let mut x = title_area.x + 3;
        let y;
        let width;
        let mut height = 1;

        (y, width) = match &edit_state.entry {
            SessionEntry::NonSet(non_set_entry) => match non_set_entry {
                NonSetEntry::Title => (title_area.y + 2, title_area.width - 5),
                NonSetEntry::Repeat => {
                    x = repeat_area.x + 10;
                    (repeat_area.y + 2, 4)
                }
            },
            SessionEntry::Set(set_entry) => {
                let y = match set_entry {
                    SetEntry::StartSet => start_set_area.y,
                    SetEntry::Set(idx) => sets_area.y + cmp::min(*idx as u16, sets_area.height - 1),
                    SetEntry::Intermission => intermission_area.y,
                    SetEntry::EndSet => end_set_area.y,
                } + 2;

                let width = match edit_state.field {
                    SetField::Name => start_set_area.width - 5,
                    SetField::Duration => {
                        x = start_set_area.right() - 5;
                        5
                    }
                };
                (y, width)
            }
        };

        height += buffer_text_width / width;

        let content_area = Rect::new(x, y, width, height);

        [content_area, content_area.outer(Margin::new(2, 1))]
    }
}
