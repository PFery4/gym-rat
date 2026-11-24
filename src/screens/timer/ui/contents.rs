use crate::{
    screens::timer::{CountDownTimerScreen, seven_segment_display, ui::layout},
    time::duration_display::DurationDisplay,
    ui,
};
use ratatui::{
    layout::Constraint,
    style::{Color, Style, Stylize},
    symbols::merge::MergeStrategy,
    text::{Line, Text},
    widgets::{Block, BorderType, Borders, Cell, Padding, Paragraph, Row, Table},
};
use tokio::time::Duration;

impl CountDownTimerScreen {
    pub fn get_remaining_duration_until_next_set(&self) -> Option<Duration> {
        self.sets_timestamps_w_inter
            .get(self.get_current_set_idx(false)?)
            .map(|(_begin, end)| end.saturating_sub(self.timer.get_elapsed_duration()))
    }

    pub fn get_current_set_name(&self) -> Option<&str> {
        self.session
            .get_set(self.get_current_set_idx(false)?, false)
            .map(|set| set.get_name())
    }

    pub fn get_next_non_intermission_set_name(&self) -> Option<&str> {
        self.session
            .get_set(self.get_current_set_idx(true)? + 1, true)
            .map(|set| set.get_name())
    }

    pub fn get_ui_elements<'a>(&'a self) -> (Duration, &'a str, usize, &'a str) {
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

    pub fn get_sub_minute_nums_displays(
        duration_display: &DurationDisplay,
    ) -> [Paragraph<'static>; 5] {
        let [s_par, ss_par] = duration_display.get_seconds().map(|digit| {
            CountDownTimerScreen::get_num_display_paragraph(seven_segment_display::get_num_string(
                &digit,
            ))
        });

        let [_ms, cs, ds] = duration_display.get_millis();
        let [cs_par, ds_par] = [cs, ds].map(|digit| {
            CountDownTimerScreen::get_num_display_paragraph(seven_segment_display::get_num_string(
                &digit,
            ))
        });

        let sep = CountDownTimerScreen::get_num_display_paragraph(
            seven_segment_display::SECOND_SEPARATOR,
        );
        [ss_par, s_par, sep, ds_par, cs_par]
    }

    pub fn get_minute_nums_displays(duration_display: &DurationDisplay) -> [Paragraph<'static>; 3] {
        let [m_par, mm_par] = duration_display.get_minutes().map(|digit| {
            CountDownTimerScreen::get_num_display_paragraph(seven_segment_display::get_num_string(
                &digit,
            ))
        });

        let sep = CountDownTimerScreen::get_num_display_paragraph(
            seven_segment_display::MINUTE_SEPARATOR,
        );
        [mm_par, m_par, sep]
    }

    pub fn get_current_set_paragraph<'a>(current_set_msg: &'a str) -> Paragraph<'a> {
        Paragraph::new(current_set_msg.to_uppercase()).centered()
    }

    pub fn get_info_first_line(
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

    pub fn get_info_second_line(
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

    pub fn get_num_display_paragraph<'a>(content: &'a str) -> Paragraph<'a> {
        Paragraph::new(Text::styled(content, Style::default().bold()))
            .block(
                Block::default()
                    .borders(Borders::NONE)
                    .style(Style::default()),
            )
            .fg(Color::White)
            .centered()
    }

    pub fn get_block() -> Block<'static> {
        Block::default()
            .border_style(Style::default())
            .border_type(BorderType::Rounded)
            .borders(Borders::ALL)
            .merge_borders(MergeStrategy::Fuzzy)
            .padding(Padding::horizontal(1))
    }
}
