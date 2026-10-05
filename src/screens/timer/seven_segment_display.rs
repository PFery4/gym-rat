use color_eyre::eyre::{self, eyre};

pub const HEIGHT: u16 = 7;
pub const WIDTH: u16 = 8;
pub const SEP_WIDTH: u16 = 2;

pub const ZERO: &str =
    include_str!("../../../../hiit-tui/data/seven-segment_display/7x8/braille/0.txt");
pub const ONE: &str =
    include_str!("../../../../hiit-tui/data/seven-segment_display/7x8/braille/1.txt");
pub const TWO: &str =
    include_str!("../../../../hiit-tui/data/seven-segment_display/7x8/braille/2.txt");
pub const THREE: &str =
    include_str!("../../../../hiit-tui/data/seven-segment_display/7x8/braille/3.txt");
pub const FOUR: &str =
    include_str!("../../../../hiit-tui/data/seven-segment_display/7x8/braille/4.txt");
pub const FIVE: &str =
    include_str!("../../../../hiit-tui/data/seven-segment_display/7x8/braille/5.txt");
pub const SIX: &str =
    include_str!("../../../../hiit-tui/data/seven-segment_display/7x8/braille/6.txt");
pub const SEVEN: &str =
    include_str!("../../../../hiit-tui/data/seven-segment_display/7x8/braille/7.txt");
pub const EIGHT: &str =
    include_str!("../../../../hiit-tui/data/seven-segment_display/7x8/braille/8.txt");
pub const NINE: &str =
    include_str!("../../../../hiit-tui/data/seven-segment_display/7x8/braille/9.txt");
pub const SEPARATOR: &str =
    include_str!("../../../../hiit-tui/data/seven-segment_display/7x8/braille/separator.txt");

pub fn get_num_string(num: u64) -> eyre::Result<&'static str> {
    match num {
        0 => Ok(ZERO),
        1 => Ok(ONE),
        2 => Ok(TWO),
        3 => Ok(THREE),
        4 => Ok(FOUR),
        5 => Ok(FIVE),
        6 => Ok(SIX),
        7 => Ok(SEVEN),
        8 => Ok(EIGHT),
        9 => Ok(NINE),
        _ => Err(eyre!("Not a single digit")),
    }
}
