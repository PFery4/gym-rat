use ratatui::{
    layout::Rect,
    symbols::border,
    text::Span,
    widgets::{BorderType, Clear, Widget},
};

use crate::ui;

pub struct TabWidget<'a> {
    title: &'a str,
    offset: u16,
    border_set: border::Set<'a>,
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

        Clear.render(area, buf);

        buf[(x_left, y_top)].set_symbol(self.border_set.top_left);
        buf[(x_left, y_bottom)].set_symbol(self.border_set.bottom_right);

        buf.set_span(
            x_left + 1,
            y_top,
            &Span::raw(
                self.border_set
                    .horizontal_top
                    .repeat(tab_top_width as usize),
            ),
            tab_top_width,
        );
        let text_line = Span::raw(self.title).into_centered_line();
        text_line.render(text_area, buf);

        buf[(x_right, y_top)].set_symbol(self.border_set.top_right);
        buf[(x_right, y_bottom)].set_symbol(self.border_set.bottom_left);
    }
}
