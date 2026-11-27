use ratatui::{
    layout::Rect,
    style::Style,
    symbols::border,
    text::Span,
    widgets::{Block, BorderType, Widget},
};

use crate::ui;

pub struct TabWidget<'a> {
    title: &'a str,
    offset: u16,
    border_set: border::Set<'a>,
    style: Style,
    border_style: Style,
}

impl<'a> TabWidget<'a> {
    pub const fn offset(mut self, offset: u16) -> Self {
        self.offset = offset;
        self
    }

    pub const fn border_type(mut self, border_type: BorderType) -> Self {
        self.border_set = border_type.to_border_set();
        self
    }

    pub const fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    pub const fn border_style(mut self, border_style: Style) -> Self {
        self.border_style = border_style;
        self
    }

    pub fn compute_render_area_from_block_area(&self, block_area: Rect) -> Rect {
        Rect::new(
            block_area.left() + 1 + self.offset,
            block_area.top() - 1,
            ui::get_character_count(self.title) as u16 + 4,
            2,
        )
    }

    pub fn render_from_block_area(self, block_area: Rect, buf: &mut ratatui::prelude::Buffer) {
        self.render(self.compute_render_area_from_block_area(block_area), buf);
    }
}

impl<'a> From<&'a str> for TabWidget<'a> {
    fn from(value: &'a str) -> Self {
        Self {
            title: value,
            offset: 0,
            border_set: BorderType::Plain.to_border_set(),
            style: Style::default(),
            border_style: Style::default(),
        }
    }
}

impl<'a> Widget for &TabWidget<'a> {
    fn render(self, area: Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let y_top = area.top();
        let y_bottom = y_top + 1;

        let x_left = area.left();
        let x_right = area.right() - 1;

        let tab_top_width = area.width - 2;
        let text_width = area.width - 4;

        let text_area = Rect::new(x_left + 2, y_bottom, text_width, 1);

        ui::clear_content_inside_area(area, buf);
        Block::new().style(self.style).render(area, buf);

        buf[(x_left, y_top)]
            .set_symbol(self.border_set.top_left)
            .set_style(self.border_style);
        buf[(x_left, y_bottom)]
            .set_symbol(self.border_set.bottom_right)
            .set_style(self.border_style);

        buf.set_span(
            x_left + 1,
            y_top,
            &Span::raw(
                self.border_set
                    .horizontal_top
                    .repeat(tab_top_width as usize),
            )
            .style(self.border_style),
            tab_top_width,
        );
        let text_line = Span::raw(self.title).into_centered_line().style(self.style);
        text_line.render(text_area, buf);

        buf[(x_right, y_top)]
            .set_symbol(self.border_set.top_right)
            .set_style(self.border_style);
        buf[(x_right, y_bottom)]
            .set_symbol(self.border_set.bottom_left)
            .set_style(self.border_style);
    }
}
