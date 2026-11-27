use ratatui::{
    buffer::{Buffer, Cell},
    layout::Rect,
    style::Modifier,
};
use unicode_segmentation::UnicodeSegmentation;

pub mod colour_scheme;
pub mod popup;
pub mod tab_widget;

const TRAILING_SUSPENSION: &str = "...";
const TRAILING_SUSPENSION_CHAR_COUNT: usize = 3;

pub const fn max(a: u16, b: u16) -> u16 {
    if a > b { a } else { b }
}

pub fn get_character_count(msg: &str) -> usize {
    msg.graphemes(true).count()
}

pub fn trim_to_character_limit(msg: &str, char_limit: usize) -> String {
    if get_character_count(msg) <= char_limit {
        msg.to_string()
    } else {
        msg[..char_limit - TRAILING_SUSPENSION_CHAR_COUNT].to_string() + TRAILING_SUSPENSION
    }
}

pub fn clear_cell_content(cell: &mut Cell) -> () {
    cell.set_symbol(" ");
    cell.modifier = Modifier::empty();
}

pub fn apply_to_area<F>(area: Rect, buf: &mut Buffer, predicate: F)
where
    F: Fn(&mut Cell) -> (),
{
    for x in area.left()..area.right() {
        for y in area.top()..area.bottom() {
            predicate(&mut buf[(x, y)]);
        }
    }
}

pub fn clear_content_inside_area(area: Rect, buf: &mut Buffer) {
    apply_to_area(area, buf, clear_cell_content);
}
