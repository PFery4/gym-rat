use crate::{
    screens::{
        command_hints,
        timer::{CountDownTimerScreen, seven_segment_display},
    },
    session::time_period::TimePeriod,
    timer::get_hh_mm_ss,
};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Direction, Flex, Layout, Rect},
    style::{Color, Style, Stylize},
    text::Text,
    widgets::{Block, Borders, Clear, Paragraph, Widget},
};
use tokio::time::Duration;

impl Widget for &CountDownTimerScreen {
    fn render(self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized,
    {
        let timer_info_rect = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(12)])
            .flex(Flex::Center)
            .split(area);
        let sections = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(7),
                Constraint::Length(2),
                Constraint::Length(1),
            ])
            .flex(Flex::SpaceBetween)
            .split(timer_info_rect[0]);

        let timer_display_sections = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Length(42)])
            .flex(Flex::Center)
            .split(sections[0]);
        let timer_displays = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Length(8),
                Constraint::Length(8),
                Constraint::Length(2),
                Constraint::Length(8),
                Constraint::Length(8),
            ])
            .flex(Flex::SpaceBetween)
            .split(timer_display_sections[0]);

        let [mins_tens, mins_digits, secs_tens, secs_digits] = get_display_digits(
            self.session
                .get_remaining_duration_until_next_set()
                .unwrap_or(Duration::ZERO),
        );
        let mins_tens = get_num_display_paragraph(get_num_string(mins_tens));
        let mins_digits = get_num_display_paragraph(get_num_string(mins_digits));
        let colon = get_num_display_paragraph(seven_segment_display::COLON.to_string());
        let secs_tens = get_num_display_paragraph(get_num_string(secs_tens));
        let secs_digits = get_num_display_paragraph(get_num_string(secs_digits));

        let set_info_text = Paragraph::new(Text::styled(
            format!(
                "\
                    {}/{}  -  {}\n\
                    (up next: {})\
                    ",
                self.session
                    .get_current_set_index()
                    .unwrap_or(self.session.get_total_amount_of_sets() - 1)
                    + 1,
                self.session.get_total_amount_of_sets(),
                self.session
                    .get_current_set_name()
                    .unwrap_or("END")
                    .to_uppercase(),
                if let Some(index) = self.session.get_current_set_index() {
                    if let Some(set) = self.session.get_set(index + 1) {
                        set.get_name()
                    } else {
                        "END"
                    }
                } else {
                    "END"
                }
            ),
            Style::default(),
        ))
        .centered();
        let time_info_text = Paragraph::new(Text::styled(
            format!(
                "{} / {}  {}  {}\n",
                readable_duration(self.timer.get_elapsed_duration()),
                readable_duration(self.session.get_total_duration()),
                if self.timer.is_paused() { "⏵" } else { "⏸" },
                readable_duration(self.timer.get_remaining_duration()),
            ),
            Style::default(),
        ))
        .centered();

        mins_tens.render(timer_displays[0], buf);
        mins_digits.render(timer_displays[1], buf);
        colon.render(timer_displays[2], buf);
        secs_tens.render(timer_displays[3], buf);
        secs_digits.render(timer_displays[4], buf);

        set_info_text.render(sections[1], buf);
        time_info_text.render(sections[2], buf);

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

fn get_display_digits(duration: Duration) -> [u64; 4] {
    let [_, mm, ss] = get_hh_mm_ss(duration);
    [mm / 10, mm % 10, ss / 10, ss % 10]
}

pub fn readable_duration(duration: Duration) -> String {
    let digits = get_display_digits(duration);
    format!("{}{}:{}{}", digits[0], digits[1], digits[2], digits[3],)
}

fn get_num_string(num: u64) -> String {
    let num_str = match num {
        0 => seven_segment_display::ZERO,
        1 => seven_segment_display::ONE,
        2 => seven_segment_display::TWO,
        3 => seven_segment_display::THREE,
        4 => seven_segment_display::FOUR,
        5 => seven_segment_display::FIVE,
        6 => seven_segment_display::SIX,
        7 => seven_segment_display::SEVEN,
        8 => seven_segment_display::EIGHT,
        9 => seven_segment_display::NINE,
        _ => panic!("NOT A SINGLE DIGIT!"),
    };
    num_str.to_string()
}

fn get_num_display_paragraph<'a>(string: String) -> Paragraph<'a> {
    Paragraph::new(Text::styled(string, Style::default().bold()))
        .block(
            Block::default()
                .borders(Borders::NONE)
                .style(Style::default()),
        )
        .fg(Color::White)
        // .bg(Color::Black)
        .centered()
}
