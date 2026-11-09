use crate::{
    app::{App, Screen},
    screens::{session_select::session_edit_widget, timer},
};
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Rect},
    style::{Modifier, Style, Stylize},
    text::{Line, Span, Text},
    widgets::Widget,
};

const MINIMUM_HEIGHT: u16 = if session_edit_widget::ui::layout::spacing::MINIMUM_WIDGET_HEIGHT
    > timer::ui::layout::spacing::TOTAL_HEIGHT
{
    session_edit_widget::ui::layout::spacing::MINIMUM_WIDGET_HEIGHT
} else {
    timer::ui::layout::spacing::TOTAL_HEIGHT
};
const MINIMUM_WIDTH: u16 = 80;

fn render_window_size_warning(area: Rect, buf: &mut Buffer) {
    let info_text = |current_dim: u16, minimum_dim: u16| {
        if current_dim < minimum_dim {
            Span::styled(
                format!("{} (< {})", current_dim, minimum_dim),
                Style::new()
                    .fg(ratatui::style::Color::Red)
                    .add_modifier(Modifier::BOLD),
            )
        } else {
            Span::styled(
                format!("{} (>= {})", current_dim, minimum_dim),
                Style::new().fg(ratatui::style::Color::Green),
            )
        }
    };

    let width_info = info_text(area.width, MINIMUM_WIDTH);
    let height_info = info_text(area.height, MINIMUM_HEIGHT);

    let warning_message = Line::from("Terminal size too small:").bold();
    let width_line = Line::from(vec!["Width: ".into(), width_info]);
    let height_line = Line::from(vec!["Height: ".into(), height_info]);

    let warning_text = Text::from(vec![warning_message, width_line, height_line]).centered();
    let render_area = area.centered(
        Constraint::Length(warning_text.width() as u16),
        Constraint::Length(warning_text.height() as u16),
    );

    warning_text.render(render_area, buf);
}

impl Widget for &mut App {
    /// Renders the user interface widgets.
    ///
    // This is where you add new widgets.
    // See the following resources:
    // - https://docs.rs/ratatui/latest/ratatui/widgets/index.html
    // - https://github.com/ratatui/ratatui/tree/master/examples
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width < MINIMUM_WIDTH || area.height < MINIMUM_HEIGHT {
            render_window_size_warning(area, buf);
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
