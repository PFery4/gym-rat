use crate::screens::{
    command_hints,
    session_select::{ScreenState, SessionSelectScreen},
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

        title.render(sections[0], buf);
        StatefulWidget::render(session_list, body_sections[0], buf, &mut self.list_state);
        self.session_display_widget.render(body_sections[1], buf);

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

        if let ScreenState::NewSessionPopup(string_buffer) = &self.state {
            let popup_block = Block::default()
                .borders(Borders::NONE)
                .style(Style::default());
            let popup_text = format!("Enter new Session Title:\n{}", string_buffer);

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

        if self.show_hints {
            let command_hint_block = Block::default();
            let hint_text = command_hints::SESSION_SELECT_HINT;
            let text_height =
                hint_text.as_bytes().iter().filter(|&&c| c == b'\n').count() as u16 + 1;
            let bottom_area = Rect::new(0, area.height - text_height, area.width, text_height);

            Clear.render(bottom_area, buf);
            let hint_paragraph = Paragraph::new(hint_text).block(command_hint_block);
            hint_paragraph.render(bottom_area, buf);
        }
    }
}
