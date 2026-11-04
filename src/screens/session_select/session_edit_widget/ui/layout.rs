use ratatui::layout::{Constraint, Flex, Layout, Margin, Rect, Spacing};

use crate::{
    screens::session_select::session_edit_widget::{
        NonSetEntry, SessionEditState, SessionEditWidget, SessionEntry, SetEntry, SetField,
    },
    session::Session,
};

pub const MINIMUM_SETS_SHOWN: u16 = 5;
pub const TAB_LEFT_OFFSET: u16 = 1;
pub const PREFIX_WIDTH: u16 = 2;
pub const SET_TIME_DISPLAY_WIDTH: u16 = 5;
pub const BLOCK_PADDING: u16 = 1;
pub const OVERLAP_HEIGHT: u16 = 2;
pub const MARGIN_HEIGHT: u16 = 0;
pub const TITLE_BLOCK_HEIGHT: u16 = 2;
pub const START_SET_BLOCK_HEIGHT: u16 = 2;
pub const REPEAT_GAP_HEIGHT: u16 = 3;
pub const INTERMISSION_BLOCK_HEIGHT: u16 = 2;
pub const END_SET_BLOCK_HEIGHT: u16 = 1;
pub const SUMMARY_INFO_BLOCK_HEIGHT: u16 = 1;

impl SessionEditWidget {
    pub fn get_set_table_cell_widths() -> [Constraint; 3] {
        [
            Constraint::Length(PREFIX_WIDTH),
            Constraint::Fill(1),
            Constraint::Length(SET_TIME_DISPLAY_WIDTH),
        ]
    }

    pub fn get_layout_areas(area: Rect, session: &Session) -> [Rect; 9] {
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
            Constraint::Length(MARGIN_HEIGHT + OVERLAP_HEIGHT),
            Constraint::Length(TITLE_BLOCK_HEIGHT + OVERLAP_HEIGHT),
            Constraint::Length(START_SET_BLOCK_HEIGHT + OVERLAP_HEIGHT),
            Constraint::Min(sets_min_constraint + REPEAT_GAP_HEIGHT + OVERLAP_HEIGHT),
            Constraint::Length(INTERMISSION_BLOCK_HEIGHT + OVERLAP_HEIGHT),
            Constraint::Length(END_SET_BLOCK_HEIGHT + OVERLAP_HEIGHT),
            Constraint::Length(SUMMARY_INFO_BLOCK_HEIGHT + OVERLAP_HEIGHT),
        ])
        .spacing(Spacing::Overlap(1))
        .flex(Flex::Start)
        .areas(area);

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
        .areas(setblock_block_area.inner(Margin::new(BLOCK_PADDING + 1, 1)));

        [
            margin_for_title_tab_area,
            title_block_area,
            start_set_block_area,
            setblock_block_area,
            sets_area,
            repeat_area,
            intermission_block_area,
            end_set_block_area,
            summary_info_block_area,
        ]
    }

    pub fn get_popup_area(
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
}
