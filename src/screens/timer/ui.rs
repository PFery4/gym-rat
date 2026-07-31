use crate::{
    screens::{
        command_hints,
        timer::{
            CountDownTimerScreen,
            seven_segment_display::{self, NUM_DISPLAY_HEIGHT, NUM_DISPLAY_WIDTH},
        },
    },
    session::time_period::TimePeriod,
    time::duration_display::DurationDisplay,
};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Direction, Flex, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Text},
    widgets::{Block, Borders, Clear, Paragraph, Widget},
};
use tokio::time::Duration;

const SEVEN_SEGMENT_DISPLAY_SPACING: u16 = 2;
const GET_READY_ASCII: &str = include_str!("../../../data/ascii/get_ready.txt");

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

impl Widget for &CountDownTimerScreen {
    fn render(self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized,
    {
        let centered_display_banner = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(NUM_DISPLAY_HEIGHT),
                Constraint::Length(1),
                Constraint::Length(3),
            ])
            .flex(Flex::Center)
            .split(area);

        let clock_banner = centered_display_banner[0];
        let info_display_banner = centered_display_banner[2];

        let clock_rect = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Length(
                4 * NUM_DISPLAY_WIDTH + 4 * SEVEN_SEGMENT_DISPLAY_SPACING + 2,
            )])
            .flex(Flex::Center)
            .split(clock_banner);
        let seven_segment_displays = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Length(NUM_DISPLAY_WIDTH),
                Constraint::Length(NUM_DISPLAY_WIDTH),
                Constraint::Length(2),
                Constraint::Length(NUM_DISPLAY_WIDTH),
                Constraint::Length(NUM_DISPLAY_WIDTH),
            ])
            .flex(Flex::SpaceBetween)
            .split(clock_rect[0]);

        let duration_display = match &self.initial_delay_timer {
            Some(timer) => {
                let get_ready_paragraph =
                    Paragraph::new(Text::styled(GET_READY_ASCII, Style::default())).centered();

                get_ready_paragraph.render(info_display_banner, buf);

                DurationDisplay::from(timer.get_remaining_duration())
            }
            None => {
                let set_info_line = Line::from(format!(
                    "{}/{} - {}",
                    self.session
                        .get_current_set_index()
                        .unwrap_or(self.session.get_total_amount_of_sets() - 1)
                        + 1,
                    self.session.get_total_amount_of_sets(),
                    self.session
                        .get_current_set_name()
                        .unwrap_or("END")
                        .to_uppercase(),
                ))
                .style(Style::default())
                .centered();
                let up_next_line = Line::from(format!(
                    "(up next: {})",
                    if let Some(set_index) = self.session.get_current_set_index() {
                        if let Some(set) = self.session.get_set(set_index + 1) {
                            set.get_name()
                        } else {
                            "END"
                        }
                    } else {
                        "END"
                    }
                ))
                .style(Style::default())
                .centered();
                let time_info_text = Line::from(format!(
                    "{} / {} {} {}",
                    DurationDisplay::from(self.timer.get_elapsed_duration()),
                    DurationDisplay::from(self.session.get_total_duration()),
                    if self.timer.is_paused() { "⏵" } else { "⏸" },
                    DurationDisplay::from(self.timer.get_remaining_duration()),
                ))
                .style(Style::default())
                .centered();

                let info_paragraph =
                    Paragraph::new(vec![set_info_line, up_next_line, time_info_text]).centered();
                info_paragraph.render(info_display_banner, buf);

                DurationDisplay::from(
                    self.session
                        .get_remaining_duration_until_next_set()
                        .unwrap_or(Duration::ZERO),
                )
            }
        };
        let [_, _, mm, m, ss, s] = duration_display.get_clock_display_digits();

        let mm_par = get_num_display_paragraph(mm);
        let m_par = get_num_display_paragraph(m);
        let colon = get_num_display_paragraph(seven_segment_display::COLON);
        let ss_par = get_num_display_paragraph(ss);
        let s_par = get_num_display_paragraph(s);

        mm_par.render(seven_segment_displays[0], buf);
        m_par.render(seven_segment_displays[1], buf);
        colon.render(seven_segment_displays[2], buf);
        ss_par.render(seven_segment_displays[3], buf);
        s_par.render(seven_segment_displays[4], buf);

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
    }
}
