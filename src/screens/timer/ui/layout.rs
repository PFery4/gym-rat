use ratatui::layout::{Constraint, Flex, Layout, Offset, Rect, Size, Spacing};

use crate::screens::timer::CountDownTimerScreen;

mod seven_segment_display {
    pub use crate::screens::timer::seven_segment_display::layout::{HEIGHT, SEP_WIDTH, WIDTH};
    const SPACING: u16 = 2;
    pub const SUB_MINUTE_DISPLAY_WIDTH: u16 = 4 * (WIDTH + SPACING) + SEP_WIDTH;
    pub const TOTAL_DISPLAY_WIDTH: u16 = 6 * WIDTH + 7 * SPACING + 2 * SEP_WIDTH;
}

mod timer_block {
    pub const LEFT_RIGHT_MARGIN: u16 = 5;
    pub const UP_DOWN_MARGIN: u16 = 1;
    pub const HEIGHT: u16 = super::seven_segment_display::HEIGHT + 2 * UP_DOWN_MARGIN + 2 + 1;
}

pub mod current_set_info_block {
    pub use super::TOTAL_WIDTH;
    pub const LEFT_RIGHT_MARGIN: u16 = 2;
    pub const WIDTH: u16 = TOTAL_WIDTH - 2 * LEFT_RIGHT_MARGIN;
    pub const HEIGHT: u16 = 3;
}

pub mod info_block {
    pub const LEFT_RIGHT_MARGIN: u16 = 5;
    pub const TEXT_HEIGHT: u16 = 2;
    pub const TEXT_WIDTH: u16 = super::TOTAL_WIDTH - 2 * (LEFT_RIGHT_MARGIN + 1);
    pub const HEIGHT: u16 = TEXT_HEIGHT + 1 + 2;
}

pub const TOTAL_WIDTH: u16 =
    seven_segment_display::TOTAL_DISPLAY_WIDTH + 2 * (timer_block::LEFT_RIGHT_MARGIN + 1);
pub const TOTAL_HEIGHT: u16 = timer_block::HEIGHT + info_block::HEIGHT - 1;

impl<'a> CountDownTimerScreen<'a> {
    pub fn get_layout_areas(area: Rect) -> [Rect; 7] {
        let [timer_block_area, info_block_area] = Layout::vertical([
            Constraint::Length(timer_block::HEIGHT),
            Constraint::Length(info_block::HEIGHT),
        ])
        .spacing(Spacing::Overlap(1))
        .flex(Flex::Center)
        .areas(area.centered(
            Constraint::Length(TOTAL_WIDTH),
            Constraint::Length(TOTAL_HEIGHT),
        ));
        let current_set_block_area = Rect::from(info_block_area)
            .offset(Offset::new(0, -1))
            .resize(Size::new(
                info_block_area.width,
                current_set_info_block::HEIGHT,
            ))
            .centered_horizontally(Constraint::Length(current_set_info_block::WIDTH));
        let clock_area = Rect::from(timer_block_area)
            .offset(Offset::new(0, 2))
            .resize(Size::new(
                timer_block_area.width,
                seven_segment_display::HEIGHT,
            ))
            .centered_horizontally(Constraint::Length(
                seven_segment_display::TOTAL_DISPLAY_WIDTH,
            ));
        let info_area_1 = Rect::from(info_block_area)
            .offset(Offset::new(0, 2))
            .resize(Size::new(info_block_area.width, 1))
            .centered_horizontally(Constraint::Length(info_block::TEXT_WIDTH));
        let info_area_2 = Rect::from(info_area_1).offset(Offset::new(0, 1));

        let paused_popup_area = Rect::from(clock_area)
            .offset(Offset::new(0, 2))
            .resize(Size::new(clock_area.width, 3))
            .centered_horizontally(Constraint::Length(10));

        [
            timer_block_area,
            info_block_area,
            current_set_block_area,
            clock_area,
            info_area_1,
            info_area_2,
            paused_popup_area,
        ]
    }

    pub fn get_full_clock_areas(clock_area: Rect) -> [Rect; 4] {
        Layout::horizontal([
            Constraint::Length(seven_segment_display::WIDTH),
            Constraint::Length(seven_segment_display::WIDTH),
            Constraint::Length(seven_segment_display::SEP_WIDTH),
            Constraint::Length(seven_segment_display::SUB_MINUTE_DISPLAY_WIDTH),
        ])
        .flex(Flex::SpaceBetween)
        .areas(clock_area)
    }

    pub fn get_sub_minute_centered_clock_area(clock_area: Rect) -> Rect {
        Rect::from(clock_area).centered_horizontally(Constraint::Length(
            seven_segment_display::SUB_MINUTE_DISPLAY_WIDTH,
        ))
    }

    pub fn get_sub_minute_seven_segment_displays(sub_minute_clock_area: Rect) -> [Rect; 5] {
        Layout::horizontal([
            Constraint::Length(seven_segment_display::WIDTH),
            Constraint::Length(seven_segment_display::WIDTH),
            Constraint::Length(seven_segment_display::SEP_WIDTH),
            Constraint::Length(seven_segment_display::WIDTH),
            Constraint::Length(seven_segment_display::WIDTH),
        ])
        .flex(Flex::SpaceBetween)
        .areas(sub_minute_clock_area)
    }
}
