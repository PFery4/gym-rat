use ratatui::layout::{Constraint, Rect};

use crate::screens::session_select::session_edit_widget::{
    NonSetEntry, SessionEditState, SessionEditWidget, SessionEntry, SetEntry, SetField,
};

pub const MINIMUM_SETS_SHOWN: u16 = 5;
pub const TAB_LEFT_OFFSET: u16 = 1;
pub const PREFIX_WIDTH: u16 = 2;
pub const SET_TIME_DISPLAY_WIDTH: u16 = 5;

impl SessionEditWidget {
    pub fn get_set_table_cell_widths() -> [Constraint; 3] {
        [
            Constraint::Length(PREFIX_WIDTH),
            Constraint::Fill(1),
            Constraint::Length(SET_TIME_DISPLAY_WIDTH),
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
