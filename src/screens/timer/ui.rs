use crate::{
    screens::{
        command_hints,
        timer::{CountDownTimerScreen, seven_segment_display},
    },
    session::time_period::TimePeriod,
    time::duration_display::DurationDisplay,
    ui,
};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Flex, Layout, Offset, Rect, Size, Spacing},
    style::{Color, Style, Stylize},
    symbols::merge::MergeStrategy,
    text::{Line, Text},
    widgets::{Block, BorderType, Borders, Cell, Clear, Padding, Paragraph, Row, Table, Widget},
};
use tokio::time::Duration;

mod layout {

    pub const TOTAL_WIDTH: u16 =
        seven_segment_display::TOTAL_DISPLAY_WIDTH + 2 * (timer_block::LEFT_RIGHT_MARGIN + 1);
    pub const TOTAL_HEIGHT: u16 = timer_block::HEIGHT + info_block::HEIGHT - 1;

    pub mod seven_segment_display {
        pub use crate::screens::timer::seven_segment_display::{HEIGHT, SEP_WIDTH, WIDTH};
        const SPACING: u16 = 2;
        pub const TOTAL_DISPLAY_WIDTH: u16 = 4 * (WIDTH + SPACING) + SEP_WIDTH;
    }

    pub mod timer_block {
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
}

impl CountDownTimerScreen {
    fn get_remaining_duration_until_next_set(&self) -> Option<Duration> {
        self.sets_timestamps_w_inter
            .get(self.get_current_set_idx(false)?)
            .map(|(_begin, end)| end.saturating_sub(self.timer.get_elapsed_duration()))
    }

    fn get_current_set_name(&self) -> Option<&str> {
        self.session
            .get_set(self.get_current_set_idx(false)?, false)
            .map(|set| set.get_name())
    }

    fn get_next_non_intermission_set_name(&self) -> Option<&str> {
        self.session
            .get_set(self.get_current_set_idx(true)? + 1, true)
            .map(|set| set.get_name())
    }

    fn get_ui_elements<'a>(&'a self) -> (Duration, &'a str, usize, &'a str) {
        let (duration_to_display, current_set_msg, current_set_idx, next_set_msg) =
            match &self.initial_delay_timer {
                Some(timer) => (
                    timer.get_remaining_duration(),
                    "GET READY!",
                    0,
                    self.session
                        .get_set(0, true)
                        .map(|set| set.get_name())
                        .unwrap_or("END"),
                ),
                None => (
                    self.get_remaining_duration_until_next_set()
                        .unwrap_or(Duration::ZERO),
                    self.get_current_set_name().unwrap_or("END"),
                    self.get_current_set_idx(true)
                        .map(|idx| idx + 1)
                        .unwrap_or(self.session.get_total_amount_of_sets(false)),
                    self.get_next_non_intermission_set_name().unwrap_or("END"),
                ),
            };
        (
            duration_to_display,
            current_set_msg,
            current_set_idx,
            next_set_msg,
        )
    }

    fn get_nums_displays(duration_to_display: Duration) -> [Paragraph<'static>; 5] {
        let [_hh, _h, _mm, _m, ss, s, ds, cs, _ms] =
            DurationDisplay::from(duration_to_display).get_clock_display_digits();
        let ss_par = CountDownTimerScreen::get_num_display_paragraph(ss);
        let s_par = CountDownTimerScreen::get_num_display_paragraph(s);
        let sep = CountDownTimerScreen::get_num_display_paragraph(seven_segment_display::SEPARATOR);
        let ds_par = CountDownTimerScreen::get_num_display_paragraph(ds);
        let cs_par = CountDownTimerScreen::get_num_display_paragraph(cs);

        [ss_par, s_par, sep, ds_par, cs_par]
    }

    fn get_current_set_paragraph<'a>(current_set_msg: &'a str) -> Paragraph<'a> {
        Paragraph::new(current_set_msg.to_uppercase()).centered()
    }

    fn get_info_table_1(
        current_set_idx: usize,
        total_amount_of_sets: usize,
        next_set_msg: &str,
    ) -> Table<'_> {
        let next_set_msg =
            ui::trim_to_character_limit(next_set_msg, layout::info_block::TEXT_WIDTH as usize - 22);

        Table::new(
            [Row::new([
                Cell::from(Line::from(format!(
                    "{} / {}",
                    current_set_idx, total_amount_of_sets,
                ))),
                Cell::from(Line::from(format!("Up Next: {}", next_set_msg)).right_aligned()),
            ])],
            [Constraint::Length(12), Constraint::Fill(1)],
        )
    }

    fn get_info_table_2(
        elapsed_duration: Duration,
        remaining_duration: Duration,
        total_duration: Duration,
    ) -> Table<'static> {
        Table::new(
            [Row::new([
                Cell::from(Line::from(format!(
                    "{} / {}",
                    DurationDisplay::from(elapsed_duration),
                    DurationDisplay::from(total_duration)
                ))),
                Cell::from(
                    Line::from(format!("(-{})", DurationDisplay::from(remaining_duration)))
                        .right_aligned(),
                ),
            ])],
            [Constraint::Length(19), Constraint::Fill(1)],
        )
    }

    fn get_num_display_paragraph<'a>(content: &'a str) -> Paragraph<'a> {
        Paragraph::new(Text::styled(content, Style::default().bold()))
            .block(
                Block::default()
                    .borders(Borders::NONE)
                    .style(Style::default()),
            )
            .fg(Color::White)
            // .bg(Color::Black)
            .centered()
    }

    fn get_block() -> Block<'static> {
        Block::default()
            .border_style(Style::default())
            .border_type(BorderType::Rounded)
            .borders(Borders::ALL)
            .merge_borders(MergeStrategy::Fuzzy)
            .padding(Padding::horizontal(1))
    }
}

impl Widget for &CountDownTimerScreen {
    fn render(self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized,
    {
        let [timer_block_area, info_block_area] = Layout::vertical([
            Constraint::Length(layout::timer_block::HEIGHT),
            Constraint::Length(layout::info_block::HEIGHT),
        ])
        .spacing(Spacing::Overlap(1))
        .flex(Flex::Center)
        .areas(area.centered(
            Constraint::Length(layout::TOTAL_WIDTH),
            Constraint::Length(layout::TOTAL_HEIGHT),
        ));
        let current_set_block_area = Rect::from(info_block_area)
            .offset(Offset::new(0, -1))
            .resize(Size::new(
                info_block_area.width,
                layout::current_set_info_block::HEIGHT,
            ))
            .centered_horizontally(Constraint::Length(layout::current_set_info_block::WIDTH));
        let clock_area = Rect::from(timer_block_area)
            .offset(Offset::new(0, 2))
            .resize(Size::new(
                timer_block_area.width,
                layout::seven_segment_display::HEIGHT,
            ))
            .centered_horizontally(Constraint::Length(
                layout::seven_segment_display::TOTAL_DISPLAY_WIDTH,
            ));
        let [ss_area, s_area, colon_area, ds_area, cs_area] = Layout::horizontal([
            Constraint::Length(layout::seven_segment_display::WIDTH),
            Constraint::Length(layout::seven_segment_display::WIDTH),
            Constraint::Length(layout::seven_segment_display::SEP_WIDTH),
            Constraint::Length(layout::seven_segment_display::WIDTH),
            Constraint::Length(layout::seven_segment_display::WIDTH),
        ])
        .flex(Flex::SpaceBetween)
        .areas(clock_area);
        let info_area_1 = Rect::from(info_block_area)
            .offset(Offset::new(0, 2))
            .resize(Size::new(info_block_area.width, 1))
            .centered_horizontally(Constraint::Length(layout::info_block::TEXT_WIDTH));
        let info_area_2 = Rect::from(info_area_1).offset(Offset::new(0, 1));

        let paused_popup_area = Rect::from(clock_area)
            .offset(Offset::new(0, 2))
            .resize(Size::new(clock_area.width, 3))
            .centered_horizontally(Constraint::Length(10));

        let [timer_block, info_block, current_set_block] =
            core::array::from_fn(|_| CountDownTimerScreen::get_block());

        let (duration_to_display, current_set_msg, current_set_idx, next_set_msg) =
            self.get_ui_elements();
        let [ss_par, s_par, sep, ds_par, cs_par] =
            CountDownTimerScreen::get_nums_displays(duration_to_display);

        let current_set_msg = ui::trim_to_character_limit(
            current_set_msg,
            layout::current_set_info_block::WIDTH as usize - 4,
        );
        let current_set_par = CountDownTimerScreen::get_current_set_paragraph(&current_set_msg);
        let info_table_1 = CountDownTimerScreen::get_info_table_1(
            current_set_idx,
            self.session.get_total_amount_of_sets(false),
            next_set_msg,
        );
        let info_table_2 = CountDownTimerScreen::get_info_table_2(
            self.timer.get_elapsed_duration(),
            self.timer.get_remaining_duration(),
            self.session.get_total_duration(),
        );

        ss_par.render(ss_area, buf);
        s_par.render(s_area, buf);
        sep.render(colon_area, buf);
        ds_par.render(ds_area, buf);
        cs_par.render(cs_area, buf);
        timer_block.render(timer_block_area, buf);

        info_block.render(info_block_area, buf);
        info_table_1.render(info_area_1, buf);
        info_table_2.render(info_area_2, buf);

        Clear.render(current_set_block_area, buf);
        current_set_par.render(current_set_block.inner(current_set_block_area), buf);
        current_set_block.render(current_set_block_area, buf);

        if self.show_hints {
            let command_hint_block = Block::default();
            let hint_text = command_hints::TIMER_HINT;
            let text_height =
                hint_text.as_bytes().iter().filter(|&&c| c == b'\n').count() as u16 + 1;
            let bottom_area = Rect::new(0, area.height - text_height, area.width, text_height);

            Clear.render(bottom_area, buf);
            let hint_paragraph = Paragraph::new(hint_text).block(command_hint_block);
            hint_paragraph.render(bottom_area, buf);
        }

        if let Some(timer) = &self.initial_delay_timer
            && timer.get_elapsed_duration() != Duration::ZERO
            && self.get_current_timer().is_paused()
        {
            let paused_popup_block = CountDownTimerScreen::get_block();

            let paused_popup_paragraph = Paragraph::new("PAUSED").block(paused_popup_block);
            Clear.render(paused_popup_area, buf);
            paused_popup_paragraph.render(paused_popup_area, buf);
        }
    }
}
