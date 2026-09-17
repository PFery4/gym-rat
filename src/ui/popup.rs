use ratatui::{
    style::Style,
    text::Line,
    widgets::{Block, BorderType, Borders, Clear, Padding, Paragraph, Widget},
};

const POPUP_TAIL: &str = "┴";

pub struct Popup<'a> {
    content: &'a str,
}

impl<'a> Popup<'a> {
    pub const fn new(content: &'a str) -> Self {
        Self { content }
    }
}

impl<'a> Widget for &Popup<'a> {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let popup_block = Block::default()
            .border_style(Style::default())
            .border_type(BorderType::Rounded)
            .padding(Padding::horizontal(1))
            .borders(Borders::ALL);

        let content_line = Line::from(self.content);

        let content = Paragraph::new(content_line).block(popup_block);

        Clear.render(area, buf);
        content.render(area, buf);
        buf[(area.x + 2, area.y)].set_symbol(POPUP_TAIL);
    }
}
