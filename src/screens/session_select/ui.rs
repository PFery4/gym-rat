use crate::{
    screens::{
        command_hints,
        session_select::{ScreenState, SessionSelectScreen, session_edit_widget},
    },
    ui::{self, popup::PopupBlock, tab_widget::TabWidget},
};
use ratatui::{
    layout::{Constraint, Flex, Layout, Margin, Rect},
    style::{Color, Modifier},
    text::Line,
    widgets::{
        Block, BorderType, Borders, Clear, List, Padding, Paragraph, StatefulWidget, Widget,
    },
};

impl Widget for &mut SessionSelectScreen {
    fn render(self, area: Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let [_1, contents_banner_area, _2] = Layout::vertical([
            Constraint::Percentage(10),
            Constraint::Min(session_edit_widget::ui::layout::spacing::MINIMUM_WIDGET_HEIGHT),
            Constraint::Percentage(10),
        ])
        .flex(Flex::Center)
        .areas(area);

        let [session_list_area, session_display_widget_area] =
            Layout::horizontal([Constraint::Percentage(25), Constraint::Percentage(50)])
                .flex(Flex::SpaceEvenly)
                .areas(contents_banner_area);

        let session_list_block = Block::default()
            .border_type(BorderType::Rounded)
            .borders(Borders::ALL)
            .padding(Padding::horizontal(1));
        let session_list_tab = TabWidget::new("Sessions")
            .border_type(BorderType::Rounded)
            .offset(1);
        let [_margin, session_list_block_area] =
            Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(session_list_area);

        let session_list = List::new(
            self.session_files
                .iter()
                .map(|pathbuf| pathbuf.file_stem().unwrap().to_str().unwrap())
                .collect::<Vec<&str>>(),
        )
        .style(Color::White)
        .highlight_style(Modifier::REVERSED)
        .highlight_symbol("> ");

        StatefulWidget::render(
            session_list,
            session_list_block.inner(session_list_block_area),
            buf,
            &mut self.list_state,
        );
        session_list_block.render(session_list_block_area, buf);
        session_list_tab.render_from_block_area(session_list_block_area, buf);
        self.session_display_widget
            .render(session_display_widget_area, buf);

        if let ScreenState::DeletePopup = self.state {
            let popup_content = "Delete this session? (Press d again to confirm)";
            let popup_block = PopupBlock::default();

            let popup_area = Rect::new(
                session_list_area.x + 4,
                session_list_area.y + 4 + self.list_state.selected().unwrap() as u16,
                ui::get_character_count(popup_content) as u16,
                1,
            );
            let popup_block_area = popup_area.outer(Margin::new(2, 1));

            Clear.render(popup_block_area, buf);
            popup_block.render(popup_block_area, buf);
            Paragraph::new(Line::from(popup_content)).render(popup_area, buf);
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
