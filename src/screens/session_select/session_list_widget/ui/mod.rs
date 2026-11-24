use ratatui::widgets::{BorderType, Clear, StatefulWidget, Widget};

use crate::{
    screens::session_select::session_list_widget::SessionListWidget,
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

        let session_list_prefixes = SessionListWidget::get_session_list_prefixes(
            self.session_files.len(),
            contents::prefix::FIRST_ITEM,
            contents::prefix::MIDDLE_ITEM,
            contents::prefix::LAST_ITEM,
        );
        let session_list = SessionListWidget::get_session_list(
            &self.session_files,
            session_list_prefixes,
            session_list_area.width,
        );

        let default_session_block = SessionListWidget::get_block();
        let default_session_content = SessionListWidget::get_default_session_button(
            SessionListWidget::get_default_session_button_prefix(&self.state),
            default_session_area.width,
        );

        session_list_block.render(session_list_block_area, buf);
        session_list_tab.render_from_block_area(session_list_block_area, buf);
        StatefulWidget::render(
            session_list,
            session_list_area,
            buf,
            &mut self.state.session_list_state,
        );
        default_session_block.render(default_session_block_area, buf);
        StatefulWidget::render(
            default_session_content,
            default_session_area,
            buf,
            &mut self.state.default_session_button_state,
        );

        if self.state.delete_session_popup {
            let [popup_area, popup_block_area] = SessionListWidget::get_delete_session_popup_area(
                &session_list_area,
                &self.state.session_list_state,
            );
            let popup_block = PopupBlock::default();
            let popup_content = SessionListWidget::get_delete_session_popup_content();

            Clear.render(popup_block_area, buf);
            popup_block.render(popup_block_area, buf);
            popup_content.render(popup_area, buf);
        }
    }
}
