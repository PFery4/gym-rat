use ratatui::layout::{Margin, Rect};

pub const BLOCK_HORIZONTAL_PADDING: u16 = 1;
pub const BLOCK_OVERLAP_HEIGHT: u16 = 1;

pub const TAB_HEIGHT: u16 = 1;
pub const TAB_LEFT_OFFSET: u16 = 1;

pub const ENTRY_LINE_HEIGHT: u16 = 1;

pub const MARGIN_BLOCK_HEIGHT: u16 = 2 * BLOCK_OVERLAP_HEIGHT;
pub const LINE_BLOCK_HEIGHT: u16 = ENTRY_LINE_HEIGHT + 2 * BLOCK_OVERLAP_HEIGHT;

pub fn get_inner_content_area(block_area: Rect) -> Rect {
    block_area.inner(Margin::new(BLOCK_HORIZONTAL_PADDING + 1, 1))
}

pub fn get_outer_block_area(content_area: Rect) -> Rect {
    content_area.outer(Margin::new(BLOCK_HORIZONTAL_PADDING + 1, 1))
}
