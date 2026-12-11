use crate::{
    app::{App, Screen},
    screens::{session_select::session_edit_widget, timer},
    ui::max,
};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span, Text},
    widgets::Widget,
};

const MINIMUM_HEIGHT: u16 = max(
    session_edit_widget::ui::layout::MINIMUM_WIDGET_HEIGHT,
    timer::ui::layout::TOTAL_HEIGHT,
);
const MINIMUM_WIDTH: u16 = 80;

impl<'a> App<'a> {
    fn render_window_size_warning(&self, area: Rect, buf: &mut Buffer) {
        let info_text = |current_dim: u16, minimum_dim: u16| {
            if current_dim < minimum_dim {
                Span::styled(
                    format!("{} (< {})", current_dim, minimum_dim),
                    Style::new().fg(Color::Red).bold(),
                )
            } else {
                Span::styled(
                    format!("{} (>= {})", current_dim, minimum_dim),
                    Style::new().fg(Color::Green),
                )
            }
        };

        let width_info = info_text(area.width, MINIMUM_WIDTH);
        let height_info = info_text(area.height, MINIMUM_HEIGHT);

        let warning_message = Line::from("Terminal size too small:")
            .style(self.colour_scheme.text_colour)
            .bold();
        let width_line = Line::from(vec![
            Span::styled("Width: ", Style::new().fg(self.colour_scheme.text_colour)),
            width_info,
        ]);
        let height_line = Line::from(vec![
            Span::styled("Height: ", Style::new().fg(self.colour_scheme.text_colour)),
            height_info,
        ]);

        let warning_text = Text::from(vec![warning_message, width_line, height_line]).centered();
        let render_area = area.centered(
            Constraint::Length(warning_text.width() as u16),
            Constraint::Length(warning_text.height() as u16),
        );

        warning_text.render(render_area, buf);
    }
}

impl<'a> Widget for &mut App<'a> {
    /// Renders the user interface widgets.
    ///
    // This is where you add new widgets.
    // See the following resources:
    // - https://docs.rs/ratatui/latest/ratatui/widgets/index.html
    // - https://github.com/ratatui/ratatui/tree/master/examples
    fn render(self, area: Rect, buf: &mut Buffer) {
        let mut background_style = Style::new();
        background_style.bg = self.colour_scheme.background_colour;
        buf.set_style(area, background_style);

        if area.width < MINIMUM_WIDTH || area.height < MINIMUM_HEIGHT {
            self.render_window_size_warning(area, buf);
            return ();
        }

        match &mut self.screen {
            Screen::SessionSelect(session_select_screen) => {
                session_select_screen.render(area, buf);
            }
            Screen::CountDownTimer(countdown_timer_screen) => {
                countdown_timer_screen.render(area, buf);
            }
        }
    }
}
