use std::cmp;

use ratatui::layout::{Constraint, Flex, Layout, Margin, Rect, Size, Spacing};

pub use crate::screens::session_select::ui::layout::{
    BLOCK_HORIZONTAL_PADDING, BLOCK_OVERLAP_HEIGHT, ENTRY_LINE_HEIGHT, TAB_HEIGHT, TAB_LEFT_OFFSET,
};
use crate::{
    screens::session_select::session_edit_widget::{
        NonSetEntry, SessionEditState, SessionEditWidget, SessionEntry, SetEntry, SetField,
        ui::layout,
    },
    session::Session,
};

pub const PREFIX_WIDTH: u16 = 2;
pub const SET_DURATION_PREAMBLE_WIDTH: u16 = 16;
pub const REPEAT_PREAMBLE_WIDTH: u16 = 16;

pub const SET_TIME_DISPLAY_WIDTH: u16 = 5;

pub const TITLE_TAB_BLOCK_HEIGHT: u16 = 2 * BLOCK_OVERLAP_HEIGHT;
pub const TITLE_BLOCK_HEIGHT: u16 =
    BLOCK_OVERLAP_HEIGHT + ENTRY_LINE_HEIGHT + TAB_HEIGHT + BLOCK_OVERLAP_HEIGHT;
pub const START_SET_BLOCK_HEIGHT: u16 =
    BLOCK_OVERLAP_HEIGHT + ENTRY_LINE_HEIGHT + TAB_HEIGHT + BLOCK_OVERLAP_HEIGHT;
pub const SETBLOCK_BLOCK_HEIGHT: u16 = BLOCK_OVERLAP_HEIGHT
    + MINIMUM_SETS_SHOWN
    + ENTRY_LINE_HEIGHT
    + ENTRY_LINE_HEIGHT
    + ENTRY_LINE_HEIGHT
    + TAB_HEIGHT
    + BLOCK_OVERLAP_HEIGHT;
pub const SETBLOCK_MINUS_SETLIST_HEIGHT: u16 = SETBLOCK_BLOCK_HEIGHT - MINIMUM_SETS_SHOWN;
pub const INTERMISSION_BLOCK_HEIGHT: u16 =
    BLOCK_OVERLAP_HEIGHT + ENTRY_LINE_HEIGHT + TAB_HEIGHT + BLOCK_OVERLAP_HEIGHT;
pub const END_SET_BLOCK_HEIGHT: u16 =
    BLOCK_OVERLAP_HEIGHT + ENTRY_LINE_HEIGHT + BLOCK_OVERLAP_HEIGHT;
pub const SUMMARY_INFO_BLOCK_HEIGHT: u16 =
    BLOCK_OVERLAP_HEIGHT + ENTRY_LINE_HEIGHT + BLOCK_OVERLAP_HEIGHT;

pub const MINIMUM_WIDGET_HEIGHT: u16 =
    TITLE_TAB_BLOCK_HEIGHT - BLOCK_OVERLAP_HEIGHT + TITLE_BLOCK_HEIGHT - BLOCK_OVERLAP_HEIGHT
        + START_SET_BLOCK_HEIGHT
        - BLOCK_OVERLAP_HEIGHT
        + SETBLOCK_BLOCK_HEIGHT
        - BLOCK_OVERLAP_HEIGHT
        + INTERMISSION_BLOCK_HEIGHT
        - BLOCK_OVERLAP_HEIGHT
        + END_SET_BLOCK_HEIGHT
        - BLOCK_OVERLAP_HEIGHT
        + SUMMARY_INFO_BLOCK_HEIGHT;

pub const MINIMUM_SETS_SHOWN: u16 = 5;

impl<'a> SessionEditWidget<'a> {
    pub fn get_layout_areas(area: Rect, session: &Session) -> [Rect; 15] {
        let sets_min_constraint =
            MINIMUM_SETS_SHOWN.min(session.get_setblock().get_set_names().len() as u16);

        let [
            margin_for_title_tab_area,
            title_block_area,
            start_set_block_area,
            setblock_block_area,
            intermission_block_area,
            end_set_block_area,
            summary_info_block_area,
        ] = Layout::vertical([
            Constraint::Length(TITLE_TAB_BLOCK_HEIGHT),
            Constraint::Length(TITLE_BLOCK_HEIGHT),
            Constraint::Length(START_SET_BLOCK_HEIGHT),
            Constraint::Min(sets_min_constraint + SETBLOCK_MINUS_SETLIST_HEIGHT),
            Constraint::Length(INTERMISSION_BLOCK_HEIGHT),
            Constraint::Length(END_SET_BLOCK_HEIGHT),
            Constraint::Length(SUMMARY_INFO_BLOCK_HEIGHT),
        ])
        .spacing(Spacing::Overlap(BLOCK_OVERLAP_HEIGHT))
        .flex(Flex::Start)
        .areas(area);

        let [
            title_area,
            start_set_area,
            intermission_area,
            end_set_area,
            summary_info_area,
        ] = [
            title_block_area,
            start_set_block_area,
            intermission_block_area,
            end_set_block_area,
            summary_info_block_area,
        ]
        .map(|block_area| block_area.inner(Margin::new(layout::BLOCK_HORIZONTAL_PADDING + 1, 1)))
        .map(|block_area| block_area.resize(Size::new(block_area.width, 1)));

        let [
            sets_area,
            _margin_sets_repeat_1,
            set_duration_area,
            repeat_area,
            _margin_sets_repeat_2,
        ] = Layout::vertical([
            Constraint::Min(sets_min_constraint),
            Constraint::Length(ENTRY_LINE_HEIGHT),
            Constraint::Length(ENTRY_LINE_HEIGHT),
            Constraint::Length(ENTRY_LINE_HEIGHT),
            Constraint::Length(ENTRY_LINE_HEIGHT),
        ])
        .flex(Flex::Start)
        .areas(setblock_block_area.inner(Margin::new(BLOCK_HORIZONTAL_PADDING + 1, 1)));

        [
            margin_for_title_tab_area,
            title_block_area,
            title_area,
            start_set_block_area,
            start_set_area,
            setblock_block_area,
            sets_area,
            set_duration_area,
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
        content_areas: [&Rect; 7],
        buffer_text_width: u16,
    ) -> [Rect; 2] {
        let [
            title_area,
            start_set_area,
            sets_area,
            set_duration_area,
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
                NonSetEntry::SetName(idx) => {
                    let y = sets_area.y + cmp::min(*idx as u16, sets_area.height - 1) + 2;
                    (y, sets_area.width - 5)
                }
                NonSetEntry::SetDuration => {
                    x = set_duration_area.x + 20;
                    (set_duration_area.y + 2, 4)
                }
                NonSetEntry::Repeat => {
                    x = repeat_area.x + 20;
                    (repeat_area.y + 2, 4)
                }
            },
            SessionEntry::Set(set_entry) => {
                let y = match set_entry {
                    SetEntry::StartSet => start_set_area.y,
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

        [
            content_area,
            content_area.outer(Margin::new(layout::BLOCK_HORIZONTAL_PADDING + 1, 1)),
        ]
    }
}
