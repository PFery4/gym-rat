use crate::{
    screens::{
        session_select::{ScreenState, SessionSelectScreen},
        timer::ui::readable_duration,
    },
    session::{Session, time_period::TimePeriod},
};
use ratatui::{
    layout::{Constraint, Direction, Flex, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    text::Text,
    widgets::{Block, Borders, Clear, List, Paragraph, StatefulWidget, Widget},
};

const TITLE: &str = include_str!("../../../data/ascii/session_select_title.txt");
const TITLE_COLOR: Color = Color::White;
const BANNER_COLOR: Color = Color::Rgb(149, 6, 6);

impl Widget for &mut SessionSelectScreen {
    fn render(self, area: Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        // cut the area into vertical slices.
        let sections = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(4), Constraint::Length(30)])
            .flex(Flex::SpaceAround)
            .split(area);

        // title banner.
        let title_block = Block::default()
            .borders(Borders::NONE)
            .style(Style::default());

        let title = Paragraph::new(Text::styled(TITLE, Style::default().bold()))
            .block(title_block)
            .fg(TITLE_COLOR)
            .bg(BANNER_COLOR)
            .centered();

        // cut the main area into horizontal slices.
        let body_sections = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(30), Constraint::Percentage(40)])
            .flex(Flex::SpaceAround)
            .split(sections[1]);

        // list of sessions.
        let session_filenames: Vec<&str> = self
            .session_files
            .iter()
            .map(|item| item.file_stem().unwrap().to_str().unwrap())
            .collect();
        let session_list = List::new(session_filenames)
            .style(Color::White)
            .highlight_style(Modifier::REVERSED)
            .highlight_symbol("> ");

        let selected_session = self.selected_session.as_ref().unwrap();
        let session_display_widget = SessionDisplayWidget {
            session: selected_session,
        };

        title.render(sections[0], buf);
        StatefulWidget::render(session_list, body_sections[0], buf, &mut self.list_state);
        // session_info.render(body_sections[1], buf);
        session_display_widget.render(body_sections[1], buf);

        if let ScreenState::DeletePopup = self.state {
            // let selected_filename = selected_file.file_stem().unwrap().to_str().unwrap();
            let popup_block = Block::default()
                .borders(Borders::NONE)
                .style(Style::default());
            let popup_text =
                "Are you sure you want to delete this session?\n(Press d again to confirm)";

            let popup_par = Paragraph::new(Text::styled(popup_text, Style::default()))
                .block(popup_block)
                .fg(Color::Red)
                .bg(Color::LightBlue);

            let popup_area = Rect::new(
                body_sections[0].x + 2,
                body_sections[0].y + 1 + self.list_state.selected().unwrap() as u16,
                50,
                2,
            );

            Clear.render(popup_area, buf);
            popup_par.render(popup_area, buf);
        }
    }
}

struct SessionDisplayWidget<'a> {
    session: &'a Session,
}

impl<'a> Widget for &SessionDisplayWidget<'a> {
    fn render(self, area: Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        // First Section: Displaying the Sets
        let mut preamble_paragraph = String::new();
        // the optional start_set is displayed on the first line
        if let Some(set) = self.session.get_start_set() {
            preamble_paragraph.push_str(&format!(
                "Starting with:\t\t{} ({})\n",
                set.get_name(),
                readable_duration(set.get_total_duration())
            ));
        }

        // the sets are then displayed as a list
        preamble_paragraph.push_str("Sets:");
        let preamble_block = Block::default();
        let preamble_paragraph = Paragraph::new(Text::styled(preamble_paragraph, Style::default()))
            .block(preamble_block);

        let session_sets_lines: Vec<String> = self
            .session
            .get_setblock()
            .get_sets()
            .iter()
            .map(|item| {
                format!(
                    "{} ({})",
                    item.get_name(),
                    readable_duration(item.get_total_duration())
                )
            })
            .collect();
        let sets_list = List::new(session_sets_lines);

        // after the sets, the optional end_set is displayed
        let mut postscript_paragraph = String::new();
        if let Some(set) = self.session.get_end_set() {
            postscript_paragraph.push_str(&format!(
                "Ending with:\t\t{} ({})",
                set.get_name(),
                readable_duration(set.get_total_duration())
            ));
        }
        let postscript_block = Block::default();
        let postscript_paragraph =
            Paragraph::new(Text::styled(postscript_paragraph, Style::default()))
                .block(postscript_block);

        // Second Section: Displaying the Modifiers
        // the modifiers block is displayed at the bottom of the area, showing repeat intermission
        let mut modifiers_paragraph = String::new();
        modifiers_paragraph.push_str(&format!(
            "Repeat Sets {} {}.\n",
            self.session.get_setblock().get_repeat(),
            if self.session.get_setblock().get_repeat() > 1 {
                "times"
            } else {
                "time"
            }
        ));

        let intermission_string = match self.session.get_setblock().get_intermission() {
            Some(set) => &format!(
                "Buffer in between Sets: {} ({})",
                set.get_name(),
                readable_duration(set.get_total_duration())
            ),
            None => "No Buffer in between Sets.",
        };
        modifiers_paragraph.push_str(intermission_string);
        let modifiers_block = Block::default();
        let modifiers_paragraph =
            Paragraph::new(Text::styled(modifiers_paragraph, Style::default()))
                .block(modifiers_block);

        // Third Section: Summary Information
        // the last line at the bottom shows summary info: # of sets, and total time
        let footer_paragraph = format!(
            "# of Sets: {}\t\tTotal Duration: {}",
            self.session.get_total_amount_of_sets(),
            readable_duration(self.session.get_total_duration())
        );

        let sections = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(2),
                Constraint::Fill(1),
                Constraint::Length(1),
                Constraint::Length(2),
                Constraint::Length(1),
            ])
            .split(area);

        preamble_paragraph.render(sections[0], buf);
        Widget::render(sets_list, sections[1], buf);
        postscript_paragraph.render(sections[2], buf);
        modifiers_paragraph.render(sections[3], buf);
        footer_paragraph.render(sections[4], buf);
    }
}
