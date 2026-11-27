use ratatui::{
    style::Style,
    symbols::merge::MergeStrategy,
    widgets::{Block, BorderType, Borders, Padding, StatefulWidget, Widget},
};

use crate::{
    screens::session_select::session_list_widget::SessionListWidget,
    ui::{self, popup::PopupBlock, tab_widget::TabWidget},
};

mod contents;
mod layout;

impl<'a> Widget for &mut SessionListWidget<'a> {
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

        let [border_style, header_style, prefix_style, text_style] = [
            self.colour_scheme.border_colour,
            self.colour_scheme.header_colour,
            self.colour_scheme.prefix_colour,
            self.colour_scheme.text_colour,
        ]
        .map(|colour| {
            Style::new()
                .fg(colour)
                .bg(self.colour_scheme.background_colour)
        });

        let session_list_block = Block::new()
            .border_type(BorderType::Rounded)
            .borders(Borders::ALL)
            .merge_borders(MergeStrategy::Fuzzy)
            .border_style(border_style)
            .padding(Padding::horizontal(layout::BLOCK_HORIZONTAL_PADDING));

        let session_list_tab = TabWidget::from("Sessions")
            .border_type(BorderType::Rounded)
            .offset(layout::TAB_LEFT_OFFSET)
            .style(header_style)
            .border_style(border_style);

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
            text_style,
            prefix_style,
        );

        let default_session_block = Block::new()
            .border_type(BorderType::Rounded)
            .borders(Borders::ALL)
            .merge_borders(MergeStrategy::Fuzzy)
            .border_style(border_style)
            .padding(Padding::horizontal(layout::BLOCK_HORIZONTAL_PADDING));
        let default_session_content = SessionListWidget::get_default_session_button(
            SessionListWidget::get_default_session_button_prefix(&self.state),
            default_session_area.width,
            text_style,
            prefix_style,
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
            let popup_block = PopupBlock::default().border_style(border_style);
            let popup_content =
                SessionListWidget::get_delete_session_popup_content().style(text_style);

            ui::clear_content_inside_area(popup_block_area, buf);
            popup_block.render(popup_block_area, buf);
            popup_content.render(popup_area, buf);
        }
    }
}
