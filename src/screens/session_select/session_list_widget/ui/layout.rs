use ratatui::{
    layout::{Constraint, Flex, Layout, Margin, Rect, Spacing},
    widgets::TableState,
};

use crate::screens::session_select::{
    session_list_widget::SessionListWidget,
    ui::layout::{BLOCK_OVERLAP_HEIGHT, ENTRY_LINE_HEIGHT},
};

pub use crate::screens::session_select::ui::layout::{BLOCK_HORIZONTAL_PADDING, TAB_LEFT_OFFSET};

pub const PREFIX_WIDTH: u16 = 2;

const DELETE_SESSION_MSG_WIDTH: u16 = 47;

pub const SESSIONS_TAB_BLOCK_HEIGHT: u16 = 2 * BLOCK_OVERLAP_HEIGHT;
pub const DEFAULT_SESSION_BLOCK_HEIGHT: u16 =
    BLOCK_OVERLAP_HEIGHT + ENTRY_LINE_HEIGHT + BLOCK_OVERLAP_HEIGHT;

impl<'a> SessionListWidget<'a> {
    pub fn get_layout_areas(area: Rect) -> [Rect; 4] {
        let [
            _margin_for_tab_area,
            session_list_block_area,
            default_session_block_area,
        ] = Layout::vertical([
            Constraint::Length(SESSIONS_TAB_BLOCK_HEIGHT),
            Constraint::Fill(1),
            Constraint::Length(DEFAULT_SESSION_BLOCK_HEIGHT),
        ])
        .spacing(Spacing::Overlap(1))
        .flex(Flex::Start)
        .areas(area);

        let [session_list_area, default_session_area] =
            [session_list_block_area, default_session_block_area]
                .map(|block_area| block_area.inner(Margin::new(BLOCK_HORIZONTAL_PADDING + 1, 1)));

        [
            session_list_block_area,
            session_list_area,
            default_session_block_area,
            default_session_area,
        ]
    }

    pub fn get_delete_session_popup_area(
        session_list_area: &Rect,
        list_state: &TableState,
    ) -> [Rect; 2] {
        let popup_area = Rect::new(
            session_list_area.x + PREFIX_WIDTH + 1,
            session_list_area.y + 2 + list_state.selected().unwrap_or(0) as u16,
            DELETE_SESSION_MSG_WIDTH,
            1,
        );
        [
            popup_area,
            popup_area.outer(Margin::new(BLOCK_HORIZONTAL_PADDING + 1, 1)),
        ]
    }
}
