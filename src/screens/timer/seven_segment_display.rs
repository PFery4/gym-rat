use std::fmt::Display;

use color_eyre::eyre::{self, eyre};

pub mod layout {
    pub const HEIGHT: u16 = 7;
    pub const WIDTH: u16 = 8;
    pub const SEP_WIDTH: u16 = 2;
}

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
pub const SECOND_SEPARATOR: &str =
    include_str!("../../../../hiit-tui/data/seven-segment_display/7x8/braille/sec_sep.txt");
pub const MINUTE_SEPARATOR: &str =
    include_str!("../../../../hiit-tui/data/seven-segment_display/7x8/braille/min_sep.txt");

#[derive(Clone, Copy, PartialEq)]
pub enum SingleDigitBase10 {
    ZERO,
    ONE,
    TWO,
    THREE,
    FOUR,
    FIVE,
    SIX,
    SEVEN,
    EIGHT,
    NINE,
}

impl TryFrom<u64> for SingleDigitBase10 {
    type Error = eyre::Report;

    fn try_from(value: u64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::ZERO),
            1 => Ok(Self::ONE),
            2 => Ok(Self::TWO),
            3 => Ok(Self::THREE),
            4 => Ok(Self::FOUR),
            5 => Ok(Self::FIVE),
            6 => Ok(Self::SIX),
            7 => Ok(Self::SEVEN),
            8 => Ok(Self::EIGHT),
            9 => Ok(Self::NINE),
            _ => Err(eyre!("Single digit must be within the range [0-9]")),
        }
    }
}

impl From<SingleDigitBase10> for u64 {
    fn from(value: SingleDigitBase10) -> Self {
        match value {
            SingleDigitBase10::ZERO => 0,
            SingleDigitBase10::ONE => 1,
            SingleDigitBase10::TWO => 2,
            SingleDigitBase10::THREE => 3,
            SingleDigitBase10::FOUR => 4,
            SingleDigitBase10::FIVE => 5,
            SingleDigitBase10::SIX => 6,
            SingleDigitBase10::SEVEN => 7,
            SingleDigitBase10::EIGHT => 8,
            SingleDigitBase10::NINE => 9,
        }
    }
}

impl From<SingleDigitBase10> for &str {
    fn from(value: SingleDigitBase10) -> Self {
        match value {
            SingleDigitBase10::ZERO => ZERO,
            SingleDigitBase10::ONE => ONE,
            SingleDigitBase10::TWO => TWO,
            SingleDigitBase10::THREE => THREE,
            SingleDigitBase10::FOUR => FOUR,
            SingleDigitBase10::FIVE => FIVE,
            SingleDigitBase10::SIX => SIX,
            SingleDigitBase10::SEVEN => SEVEN,
            SingleDigitBase10::EIGHT => EIGHT,
            SingleDigitBase10::NINE => NINE,
        }
    }
}

impl Display for SingleDigitBase10 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", u64::from(*self))
    }
}

pub fn split_digits_into_array<const N: usize>(number: u64) -> [SingleDigitBase10; N] {
    let mut out: [SingleDigitBase10; N] = [SingleDigitBase10::ZERO; N];
    for i in 0..N {
        out[i] = SingleDigitBase10::try_from((number / 10_u64.pow(i as u32)) % 10)
            .expect("function parameter is the remainder of a division by 10");
    }
    out
}

pub fn split_digits_into_vec(mut number: u64) -> Vec<SingleDigitBase10> {
    let mut out = vec![];
    while number > 0 {
        out.push(
            SingleDigitBase10::try_from(number % 10)
                .expect("function parameter is the remainder of a division by 10"),
        );
        number /= 10;
    }
    out
}

// pub fn get_num_string(num: &SingleDigitBase10) -> &'static str {
//     match num {
//         SingleDigitBase10::ZERO => ZERO,
//         SingleDigitBase10::ONE => ONE,
//         SingleDigitBase10::TWO => TWO,
//         SingleDigitBase10::THREE => THREE,
//         SingleDigitBase10::FOUR => FOUR,
//         SingleDigitBase10::FIVE => FIVE,
//         SingleDigitBase10::SIX => SIX,
//         SingleDigitBase10::SEVEN => SEVEN,
//         SingleDigitBase10::EIGHT => EIGHT,
//         SingleDigitBase10::NINE => NINE,
//     }
// }
