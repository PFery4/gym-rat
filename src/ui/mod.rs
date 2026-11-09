use unicode_segmentation::UnicodeSegmentation;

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
