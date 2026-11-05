use ratatui::{
    style::Style,
    widgets::{Block, BorderType, Borders, Padding, Widget},
};

const POPUP_TAIL: &str = "┴";

#[derive(Default)]
pub struct PopupBlock {}

impl<'a> Widget for &PopupBlock {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let popup_block = Block::default()
            .border_style(Style::default())
            .border_type(BorderType::Rounded)
            .padding(Padding::horizontal(1))
            .borders(Borders::ALL);

        popup_block.render(area, buf);
        buf[(area.x + 2, area.y)].set_symbol(POPUP_TAIL);
    }
}
