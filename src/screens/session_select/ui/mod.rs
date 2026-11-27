use crate::{
    screens::{
        command_hints,
        session_select::{SessionSelectScreen, session_edit_widget},
    },
    ui,
};
use ratatui::{
    layout::{Constraint, Flex, Layout, Rect},
    widgets::{Block, Paragraph, Widget},
};

pub mod layout;

impl<'a> Widget for &mut SessionSelectScreen<'a> {
    fn render(self, area: Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let [session_list_area, session_display_widget_area] =
            Layout::horizontal([Constraint::Percentage(25), Constraint::Percentage(50)])
                .flex(Flex::SpaceEvenly)
                .areas(area.centered_vertically(Constraint::Length(ui::max(
                    (area.height * 80) / 100,
                    session_edit_widget::ui::layout::MINIMUM_WIDGET_HEIGHT,
                ))));

        self.session_list_widget.render(session_list_area, buf);
        self.session_edit_widget
            .render(session_display_widget_area, buf);

        if self.show_hints {
            let command_hint_block = Block::default();
            let hint_text = command_hints::SESSION_SELECT_HINT;
            let text_height =
                hint_text.as_bytes().iter().filter(|&&c| c == b'\n').count() as u16 + 1;
            let bottom_area = Rect::new(0, area.height - text_height, area.width, text_height);

            ui::clear_content_inside_area(bottom_area, buf);
            let hint_paragraph = Paragraph::new(hint_text).block(command_hint_block);
            hint_paragraph.render(bottom_area, buf);
        }
    }
}
