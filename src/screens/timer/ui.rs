use crate::{
    screens::{
        command_hints,
        timer::{CountDownTimerScreen, seven_segment_display},
    },
    session::time_period::TimePeriod,
    time::{hhmmss::HhMmSs, mmss::MmSs},
};
use color_eyre::eyre::{self, eyre};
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

        let mm_ss = MmSs::try_from(
            self.session
                .get_remaining_duration_until_next_set()
                .unwrap_or(Duration::ZERO),
        )
        .expect("Running countdown should not exceed 59:59");
        let mm = get_num_string(mm_ss.get_mm()).expect("expecting a single digit");
        let m = get_num_string(mm_ss.get_m()).expect("expecting a single digit");
        let ss = get_num_string(mm_ss.get_ss()).expect("expecting a single digit");
        let s = get_num_string(mm_ss.get_s()).expect("expecting a single digit");

        let mm_par = get_num_display_paragraph(mm);
        let m_par = get_num_display_paragraph(m);
        let colon = get_num_display_paragraph(seven_segment_display::COLON);
        let ss_par = get_num_display_paragraph(ss);
        let s_par = get_num_display_paragraph(s);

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
                HhMmSs::try_from(self.timer.get_elapsed_duration()).expect("msg"),
                HhMmSs::try_from(self.session.get_total_duration()).expect("msg"),
                if self.timer.is_paused() { "⏵" } else { "⏸" },
                HhMmSs::try_from(self.timer.get_remaining_duration()).expect("msg"),
            ),
            Style::default(),
        ))
        .centered();

        mm_par.render(timer_displays[0], buf);
        m_par.render(timer_displays[1], buf);
        colon.render(timer_displays[2], buf);
        ss_par.render(timer_displays[3], buf);
        s_par.render(timer_displays[4], buf);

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

fn get_num_string(num: u64) -> eyre::Result<&'static str> {
    match num {
        0 => Ok(seven_segment_display::ZERO),
        1 => Ok(seven_segment_display::ONE),
        2 => Ok(seven_segment_display::TWO),
        3 => Ok(seven_segment_display::THREE),
        4 => Ok(seven_segment_display::FOUR),
        5 => Ok(seven_segment_display::FIVE),
        6 => Ok(seven_segment_display::SIX),
        7 => Ok(seven_segment_display::SEVEN),
        8 => Ok(seven_segment_display::EIGHT),
        9 => Ok(seven_segment_display::NINE),
        _ => Err(eyre!("Not a single digit")),
    }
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
