use crate::{
    screens::{command_hints, timer::CountDownTimerScreen},
    session::time_period::TimePeriod,
    time::duration_display::DurationDisplay,
    ui,
};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    symbols::merge::MergeStrategy,
    widgets::{Block, BorderType, Borders, Padding, Paragraph, Widget},
};
use tokio::time::Duration;

mod contents;
pub mod layout;

impl CountDownTimerScreen {
    fn render_clock(&self, duration_to_display: Duration, clock_area: Rect, buf: &mut Buffer)
    where
        Self: Sized,
    {
        let duration_display = DurationDisplay::from(duration_to_display);
        let clock_style = Style::new().fg(self.colour_scheme.clock_colour);

        let mut sub_minute_clock_area = Self::get_sub_minute_centered_clock_area(clock_area);

        if duration_to_display.as_secs() / 60 != 0 {
            let [mm_area, m_area, sep_area, sub_min_area] = Self::get_full_clock_areas(clock_area);
            let [mm_par, m_par, sep] =
                Self::get_minute_nums_displays(&duration_display, clock_style);

            mm_par.render(mm_area, buf);
            m_par.render(m_area, buf);
            sep.render(sep_area, buf);

            sub_minute_clock_area = sub_min_area;
        }

        let [ss_area, s_area, sep_area, ds_area, cs_area] =
            Self::get_sub_minute_seven_segment_displays(sub_minute_clock_area);
        let [ss_par, s_par, sep, ds_par, cs_par] =
            Self::get_sub_minute_nums_displays(&duration_display, clock_style);

        ss_par.render(ss_area, buf);
        s_par.render(s_area, buf);
        sep.render(sep_area, buf);
        ds_par.render(ds_area, buf);
        cs_par.render(cs_area, buf);
    }
}

impl Widget for &CountDownTimerScreen {
    fn render(self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized,
    {
        let [
            timer_block_area,
            info_block_area,
            current_set_block_area,
            clock_area,
            info_area_1,
            info_area_2,
            paused_popup_area,
        ] = CountDownTimerScreen::get_layout_areas(area);

        let [border_style, text_style] = [
            self.colour_scheme.border_colour,
            self.colour_scheme.text_colour,
        ]
        .map(|colour| {
            Style::new()
                .fg(colour)
                .bg(self.colour_scheme.background_colour)
        });

        let [timer_block, info_block] = core::array::from_fn(|_| {
            Block::new()
                .border_type(BorderType::Rounded)
                .borders(Borders::ALL)
                .merge_borders(MergeStrategy::Fuzzy)
                .border_style(border_style)
                .padding(Padding::horizontal(1))
        });

        let current_set_block = Block::new()
            .border_type(BorderType::Rounded)
            .borders(Borders::ALL)
            .border_style(border_style)
            .padding(Padding::horizontal(1));

        let (duration_to_display, current_set_msg, current_set_idx, next_set_msg) =
            self.get_ui_elements();

        let current_set_msg = ui::trim_to_character_limit(
            current_set_msg,
            layout::current_set_info_block::WIDTH as usize - 4,
        );
        let current_set_par =
            CountDownTimerScreen::get_current_set_paragraph(&current_set_msg).style(text_style);
        let info_table_1 = CountDownTimerScreen::get_info_first_line(
            current_set_idx,
            self.session.get_total_amount_of_sets(false),
            next_set_msg,
        )
        .style(text_style);
        let info_table_2 = CountDownTimerScreen::get_info_second_line(
            self.timer.get_elapsed_duration(),
            self.timer.get_remaining_duration(),
            self.session.get_total_duration(),
        )
        .style(text_style);

        self.render_clock(duration_to_display, clock_area, buf);
        timer_block.render(timer_block_area, buf);

        info_block.render(info_block_area, buf);
        info_table_1.render(info_area_1, buf);
        info_table_2.render(info_area_2, buf);

        ui::clear_content_inside_area(current_set_block_area, buf);
        current_set_par.render(current_set_block.inner(current_set_block_area), buf);
        current_set_block.render(current_set_block_area, buf);

        if self.show_hints {
            let command_hint_block = Block::default().border_style(border_style);
            let hint_text = command_hints::TIMER_HINT;
            let text_height =
                hint_text.as_bytes().iter().filter(|&&c| c == b'\n').count() as u16 + 1;
            let bottom_area = Rect::new(0, area.height - text_height, area.width, text_height);

            ui::clear_content_inside_area(bottom_area, buf);
            let hint_paragraph = Paragraph::new(hint_text).block(command_hint_block);
            hint_paragraph.render(bottom_area, buf);
        }

        if let Some(timer) = &self.initial_delay_timer
            && timer.get_elapsed_duration() != Duration::ZERO
            && self.get_current_timer().is_paused()
        {
            let paused_popup_block = Block::new()
                .border_type(BorderType::Rounded)
                .borders(Borders::ALL)
                .border_style(border_style)
                .padding(Padding::horizontal(1));

            let paused_popup_paragraph = Paragraph::new("PAUSED")
                .style(text_style)
                .block(paused_popup_block);

            ui::clear_content_inside_area(paused_popup_area, buf);
            paused_popup_paragraph.render(paused_popup_area, buf);
        }
    }
}
