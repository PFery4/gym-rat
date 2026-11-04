use crate::{
    screens::session_select::session_edit_widget::SessionEditWidget,
    ui::{popup::Popup, tab_widget::TabWidget},
};
use ratatui::{
    layout::{Constraint, Flex, Layout, Rect, Spacing},
    style::Style,
    widgets::{BorderType, Paragraph, StatefulWidget, TableState, Widget},
};
use unicode_segmentation::UnicodeSegmentation;

mod contents;
mod layout;

impl Widget for &SessionEditWidget {
    fn render(self, area: Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let Some(session_file) = self.session_file.as_ref() else {
            render_no_session(area, buf);
            return ();
        };

        let session = session_file.get_session();
        let session_title = session_file.get_session_title();

        let sets_min_constraint =
            layout::MINIMUM_SETS_SHOWN.min(session.get_setblock().get_sets().len() as u16);

        let [
            margin_for_title_tab_area,
            title_block_area,
            start_set_block_area,
            setblock_block_area,
            intermission_block_area,
            end_set_block_area,
            summary_info_block_area,
        ] = Layout::vertical([
            Constraint::Length(0 + 2),
            Constraint::Length(2 + 2),
            Constraint::Length(2 + 2),
            Constraint::Min(sets_min_constraint + 3 + 2),
            Constraint::Length(2 + 2),
            Constraint::Length(1 + 2),
            Constraint::Length(1 + 2),
        ])
        .spacing(Spacing::Overlap(1))
        .flex(Flex::Start)
        .areas(area);

        let [
            title_block,
            start_set_block,
            setblock_block,
            intermission_block,
            end_set_block,
            summary_info_block,
        ] = core::array::from_fn(|_| SessionEditWidget::get_block());

        let [
            sets_area,
            _margin_sets_repeat_1,
            repeat_area,
            _margin_sets_repeat_2,
        ] = Layout::vertical([
            Constraint::Min(sets_min_constraint),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .flex(Flex::Start)
        .areas(setblock_block.inner(setblock_block_area));

        let [
            title_tab,
            start_set_tab,
            setblock_tab,
            intermission_tab,
            end_set_tab,
        ] = [
            contents::description::TITLE,
            contents::description::START_SET,
            contents::description::SETBLOCK,
            contents::description::INTERMISSION,
            contents::description::END_SET,
        ]
        .map(|tab_name| {
            TabWidget::new(tab_name)
                .offset(layout::TAB_LEFT_OFFSET)
                .border_type(BorderType::Rounded)
        });

        let [
            title_prefix,
            start_set_prefix,
            intermission_prefix,
            end_set_prefix,
        ] = SessionEditWidget::get_non_setblock_prefixes(session, self.state.as_ref());

        let sets_prefixes = SessionEditWidget::get_set_table_prefixes(
            session.get_setblock().get_sets().len(),
            contents::prefix::FIRST_SETBLOCK_SET,
            contents::prefix::OTHER_SETBLOCK_SET,
        );

        let title_table = SessionEditWidget::get_title_table(session_title, title_prefix)
            .cell_highlight_style(Style::default().reversed());
        let mut title_table_state = TableState::default();

        let start_set_table =
            SessionEditWidget::get_optional_set_table(session.get_start_set(), start_set_prefix)
                .cell_highlight_style(Style::default().reversed());
        let mut start_set_table_state = TableState::default();

        let setblock_table =
            SessionEditWidget::get_sets_table(session.get_setblock().get_sets(), sets_prefixes)
                .cell_highlight_style(Style::default().reversed());
        let mut setblock_table_state = TableState::default();

        let end_set_table =
            SessionEditWidget::get_optional_set_table(session.get_end_set(), end_set_prefix)
                .cell_highlight_style(Style::default().reversed());
        let mut end_set_table_state = TableState::default();

        let repeat_table = SessionEditWidget::get_repeat_table(session.get_setblock().get_repeat())
            .cell_highlight_style(Style::default().reversed());
        let mut repeat_table_state = TableState::default();

        let intermission_table = SessionEditWidget::get_optional_set_table(
            session.get_setblock().get_intermission(),
            intermission_prefix,
        )
        .cell_highlight_style(Style::default().reversed());
        let mut intermission_table_state = TableState::default();

        let summary_info_table = SessionEditWidget::get_summary_table(session);

        if let Some(edit_state) = &self.state {
            SessionEditWidget::select_entry_and_field(
                edit_state,
                &mut title_table_state,
                &mut start_set_table_state,
                &mut setblock_table_state,
                &mut repeat_table_state,
                &mut intermission_table_state,
                &mut end_set_table_state,
            );
        }

        StatefulWidget::render(
            title_table,
            title_block.inner(title_block_area),
            buf,
            &mut title_table_state,
        );
        title_block.render(title_block_area, buf);
        title_tab.render_from_block_area(title_block_area, buf);

        StatefulWidget::render(
            start_set_table,
            start_set_block.inner(start_set_block_area),
            buf,
            &mut start_set_table_state,
        );
        start_set_block.render(start_set_block_area, buf);
        start_set_tab.render_from_block_area(start_set_block_area, buf);

        for y_coord in sets_area.top()..repeat_area.top() {
            buf[(sets_area.left(), y_coord)].set_symbol(contents::SETBLOCK_REPEAT_LIST_LINK);
        }
        StatefulWidget::render(setblock_table, sets_area, buf, &mut setblock_table_state);
        StatefulWidget::render(repeat_table, repeat_area, buf, &mut repeat_table_state);
        setblock_block.render(setblock_block_area, buf);
        setblock_tab.render_from_block_area(setblock_block_area, buf);

        StatefulWidget::render(
            intermission_table,
            intermission_block.inner(intermission_block_area),
            buf,
            &mut intermission_table_state,
        );
        intermission_block.render(intermission_block_area, buf);
        intermission_tab.render_from_block_area(intermission_block_area, buf);

        StatefulWidget::render(
            end_set_table,
            end_set_block.inner(end_set_block_area),
            buf,
            &mut end_set_table_state,
        );
        end_set_block.render(end_set_block_area, buf);
        end_set_tab.render_from_block_area(end_set_block_area, buf);

        Widget::render(
            summary_info_table,
            summary_info_block.inner(summary_info_block_area),
            buf,
        );
        summary_info_block.render(summary_info_block_area, buf);

        if let Some(edit_state) = &self.state {
            if let Some(string_buffer) = &edit_state.buffer {
                let popup_widget = Popup::new(string_buffer);
                let popup_area = SessionEditWidget::get_popup_area(
                    edit_state,
                    &title_block_area,
                    &start_set_block_area,
                    &sets_area,
                    &repeat_area,
                    &intermission_block_area,
                    &end_set_block_area,
                );
                popup_widget.render(popup_area, buf);
            }
        }

        if !self.session_file_is_saved() {
            let unsaved_indication = contents::description::UNSAVED;
            let indication_width = unsaved_indication.graphemes(true).count() as u16;

            let unsaved_indicator_area = Rect::new(
                margin_for_title_tab_area.right() - (indication_width + 1),
                margin_for_title_tab_area.y,
                indication_width,
                1,
            );
            let unsaved_indicator =
                Paragraph::new(unsaved_indication).style(Style::default().italic());

            unsaved_indicator.render(unsaved_indicator_area, buf);
        }
    }
}

fn render_no_session(area: Rect, buf: &mut ratatui::prelude::Buffer) {
    let text = Paragraph::new("WIP").style(Style::default()).centered();
    text.render(area, buf);
}
