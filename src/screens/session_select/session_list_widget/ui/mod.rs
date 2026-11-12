use ratatui::{
    style::Style,
    text::Line,
    widgets::{BorderType, Clear, Paragraph, StatefulWidget, Widget},
};

use crate::{
    screens::session_select::session_list_widget::{SessionListState, SessionListWidget},
    ui::{popup::PopupBlock, tab_widget::TabWidget},
};

mod contents;
mod layout;

impl Widget for &mut SessionListWidget {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let [
            session_list_block_area,
            session_list_area,
            default_session_block_area,
            default_session_area,
        ] = SessionListWidget::get_layout_areas(area);

        let session_list_block = SessionListWidget::get_block();

        let session_list_tab = TabWidget::from("Sessions")
            .border_type(BorderType::Rounded)
            .offset(layout::TAB_LEFT_OFFSET);

        let session_list = SessionListWidget::get_session_list(&self.session_files);

        let default_session_block = SessionListWidget::get_block();
        let mut default_session_highlight = Style::default();
        if let SessionListState::DefaultSession = self.state {
            default_session_highlight = default_session_highlight.reversed();
        };
        let default_session_content =
            Paragraph::new(Line::from("Default Session")).style(default_session_highlight);

        session_list_block.render(session_list_block_area, buf);
        session_list_tab.render_from_block_area(session_list_block_area, buf);
        StatefulWidget::render(
            session_list,
            session_list_area,
            buf,
            &mut self.session_list_state,
        );
        default_session_block.render(default_session_block_area, buf);
        default_session_content.render(default_session_area, buf);

        if let SessionListState::DeleteSessionPopup = self.state {
            let [popup_area, popup_block_area] = SessionListWidget::get_delete_session_popup_area(
                &session_list_area,
                &self.session_list_state,
            );
            let popup_block = PopupBlock::default();
            let popup_content = SessionListWidget::get_delete_session_popup_content();

            Clear.render(popup_block_area, buf);
            popup_block.render(popup_block_area, buf);
            popup_content.render(popup_area, buf);
        }
    }
}
