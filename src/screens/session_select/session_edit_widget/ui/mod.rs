use crate::{
    screens::session_select::session_edit_widget::SessionEditWidget,
    session::{default_session_file::DefaultSessionFile, session_file::SessionFile},
    ui::{self, popup::PopupBlock, tab_widget::TabWidget},
};
use ratatui::{
    layout::Rect,
    style::Style,
    symbols::merge::MergeStrategy,
    text::Line,
    widgets::{
        Block, BorderType, Borders, Padding, Paragraph, StatefulWidget, TableState, Widget, Wrap,
    },
};

mod contents;
pub mod layout;

impl<'a> Widget for &SessionEditWidget<'a> {
    fn render(self, area: Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let Some(session_file) = self.session_file.as_ref() else {
            // do not render anything when no SessionFile is available to display.
            return ();
        };

        let session = session_file.get_session();

        let [
            margin_for_title_tab_area,
            title_block_area,
            title_area,
            start_set_block_area,
            start_set_area,
            setblock_block_area,
            sets_area,
            set_duration_area,
            repeat_area,
            intermission_block_area,
            intermission_area,
            end_set_block_area,
            end_set_area,
            summary_info_block_area,
            summary_info_area,
        ] = SessionEditWidget::get_layout_areas(area, session);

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

        let [
            start_set_block,
            setblock_block,
            intermission_block,
            end_set_block,
            summary_info_block,
        ] = core::array::from_fn(|_| {
            Block::new()
                .border_type(BorderType::Rounded)
                .borders(Borders::ALL)
                .merge_borders(MergeStrategy::Fuzzy)
                .border_style(border_style)
                .padding(Padding::horizontal(layout::BLOCK_HORIZONTAL_PADDING))
        });

        let [start_set_tab, setblock_tab, intermission_tab, end_set_tab] = [
            contents::description::START_SET,
            contents::description::SETBLOCK,
            contents::description::INTERMISSION,
            contents::description::END_SET,
        ]
        .map(|tab_name| {
            TabWidget::from(tab_name)
                .offset(layout::TAB_LEFT_OFFSET)
                .border_type(BorderType::Rounded)
                .style(header_style)
                .border_style(border_style)
        });

        let [
            title_prefix,
            start_set_prefix,
            intermission_prefix,
            end_set_prefix,
        ] = SessionEditWidget::get_non_setblock_prefixes(session, self.state.as_ref());

        let sets_prefixes = SessionEditWidget::get_setblock_set_table_prefixes(
            session.get_setblock().get_set_names().len(),
            contents::prefix::FIRST_SETBLOCK_SET,
            contents::prefix::OTHER_SETBLOCK_SET,
        );

        let mut title_table_state = TableState::default();

        let start_set_table = SessionEditWidget::get_optional_set_table(
            session.get_start_set(),
            start_set_prefix,
            start_set_area.width,
            text_style,
            prefix_style,
        );
        let mut start_set_table_state = TableState::default();

        let setblock_table = SessionEditWidget::get_sets_table(
            session.get_setblock().get_set_names(),
            sets_prefixes,
            sets_area.width,
            text_style,
            prefix_style,
        );
        let mut setblock_table_state = TableState::default();

        let set_duration_table = SessionEditWidget::get_setblock_set_duration_table(
            session.get_setblock().get_set_duration().into(),
            text_style,
            prefix_style,
        );
        let mut set_duration_table_state = TableState::default();

        let repeat_table = SessionEditWidget::get_repeat_table(
            session.get_setblock().get_repeat().get(),
            text_style,
            prefix_style,
        );
        let mut repeat_table_state = TableState::default();

        let intermission_table = SessionEditWidget::get_optional_set_table(
            session.get_setblock().get_intermission(),
            intermission_prefix,
            intermission_area.width,
            text_style,
            prefix_style,
        );
        let mut intermission_table_state = TableState::default();

        let end_set_table = SessionEditWidget::get_optional_set_table(
            session.get_end_set(),
            end_set_prefix,
            end_set_area.width,
            text_style,
            prefix_style,
        );
        let mut end_set_table_state = TableState::default();

        let summary_info_table = SessionEditWidget::get_summary_table(session).style(text_style);

        if let Some(edit_state) = &self.state {
            SessionEditWidget::select_entry_and_field(
                edit_state,
                &mut title_table_state,
                &mut start_set_table_state,
                &mut setblock_table_state,
                &mut set_duration_table_state,
                &mut repeat_table_state,
                &mut intermission_table_state,
                &mut end_set_table_state,
            );
        }

        if let Some(file) = session_file.as_any().downcast_ref::<SessionFile>() {
            let title_table = SessionEditWidget::get_title_table(
                file.get_session_title(),
                title_prefix,
                title_area.width,
                text_style,
                prefix_style,
            );

            let title_block = Block::new()
                .border_type(BorderType::Rounded)
                .borders(Borders::ALL)
                .merge_borders(MergeStrategy::Fuzzy)
                .border_style(border_style)
                .padding(Padding::horizontal(layout::BLOCK_HORIZONTAL_PADDING));

            let title_tab = TabWidget::from(contents::description::TITLE)
                .offset(layout::TAB_LEFT_OFFSET)
                .border_type(BorderType::Rounded)
                .style(header_style)
                .border_style(border_style);

            title_block.render(title_block_area, buf);
            title_tab.render_from_block_area(title_block_area, buf);
            StatefulWidget::render(title_table, title_area, buf, &mut title_table_state);
        }

        StatefulWidget::render(
            start_set_table,
            start_set_area,
            buf,
            &mut start_set_table_state,
        );
        start_set_block.render(start_set_block_area, buf);
        start_set_tab.render_from_block_area(start_set_block_area, buf);

        for y_coord in sets_area.top()..repeat_area.top() {
            buf[(sets_area.left(), y_coord)]
                .set_symbol(contents::SETBLOCK_REPEAT_LIST_LINK)
                .set_style(prefix_style);
        }
        StatefulWidget::render(setblock_table, sets_area, buf, &mut setblock_table_state);
        StatefulWidget::render(
            set_duration_table,
            set_duration_area,
            buf,
            &mut set_duration_table_state,
        );
        StatefulWidget::render(repeat_table, repeat_area, buf, &mut repeat_table_state);
        setblock_block.render(setblock_block_area, buf);
        setblock_tab.render_from_block_area(setblock_block_area, buf);

        StatefulWidget::render(
            intermission_table,
            intermission_area,
            buf,
            &mut intermission_table_state,
        );
        intermission_block.render(intermission_block_area, buf);
        intermission_tab.render_from_block_area(intermission_block_area, buf);

        StatefulWidget::render(end_set_table, end_set_area, buf, &mut end_set_table_state);
        end_set_block.render(end_set_block_area, buf);
        end_set_tab.render_from_block_area(end_set_block_area, buf);

        if let Some((error_warning, _)) = &self.error_warning {
            Widget::render(
                SessionEditWidget::get_error_warning_msg(error_warning, summary_info_area.width),
                summary_info_area,
                buf,
            );
        } else {
            Widget::render(summary_info_table, summary_info_area, buf);
        }
        summary_info_block.render(summary_info_block_area, buf);

        if let Some(edit_state) = &self.state {
            if let Some(string_buffer) = &edit_state.buffer {
                let popup_widget = PopupBlock::default().border_style(border_style);
                let [buffer_area, popup_area] = SessionEditWidget::get_popup_area(
                    edit_state,
                    [
                        &title_area,
                        &start_set_area,
                        &sets_area,
                        &set_duration_area,
                        &repeat_area,
                        &intermission_area,
                        &end_set_area,
                    ],
                    ui::get_character_count(string_buffer) as u16,
                );

                ui::clear_content_inside_area(popup_area, buf);
                popup_widget.render(popup_area, buf);
                Paragraph::new(Line::from(string_buffer.as_str()))
                    .wrap(Wrap { trim: true })
                    .style(text_style)
                    .render(buffer_area, buf);
            }
        }

        if !self.session_file_is_saved() {
            let unsaved_indication = contents::description::UNSAVED;
            let indication_width = ui::get_character_count(unsaved_indication) as u16;

            let mut y = margin_for_title_tab_area.y;
            if let Some(_) = session_file.as_any().downcast_ref::<DefaultSessionFile>() {
                y = start_set_block_area.y - 1;
            };

            let unsaved_indicator_area = Rect::new(
                margin_for_title_tab_area.right() - (indication_width + 1),
                y,
                indication_width,
                1,
            );
            let unsaved_indicator = Paragraph::new(unsaved_indication).style(text_style.italic());

            unsaved_indicator.render(unsaved_indicator_area, buf);
        }
    }
}
