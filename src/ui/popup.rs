use ratatui::{
    style::Style,
    widgets::{Block, BorderType, Borders, Padding, Widget},
};

use crate::ui;

const POPUP_TAIL: &str = "┴";

#[derive(Default)]
pub struct PopupBlock {
    border_style: Style,
}

impl PopupBlock {
    pub const fn border_style(mut self, border_style: Style) -> Self {
        self.border_style = border_style;
        self
    }
}

impl<'a> Widget for &PopupBlock {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        ui::clear_content_inside_area(area, buf);
        let popup_block = Block::default()
            .border_style(self.border_style)
            .border_type(BorderType::Rounded)
            .padding(Padding::horizontal(1))
            .borders(Borders::ALL);

        popup_block.render(area, buf);
        buf[(area.x + 2, area.y)].set_symbol(POPUP_TAIL);
    }
}
