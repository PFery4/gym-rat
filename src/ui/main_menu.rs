use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Direction, Flex, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Text},
    widgets::{Block, Borders, Paragraph, Widget},
};
use std::{array, iter::zip};

const TITLE: &str = "
⢻⣿⡄⠀⠀⠀⢻⣿⡄⢻⣿⣿⣿⣿⣿⡄⢻⣿⣿⣿⣿⣿⡄⢻⣿⣿⣿⣿⣿⣿⣿⡄⠀⠀⠀⠀⢻⣿⣿⣿⣿⣿⣿⡟⠀⣿⣿⠀⠀⠀⠀⣿⣿⠀⢻⣿⣿⣿⣿⡟
⠘⣿⣧⣤⣤⣤⣼⣿⣧⠀⠀⠘⣿⣧⠀⠀⠀⠀⠘⣿⣧⠀⠀⠀⠀⠀⠘⣿⣧⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣿⣿⠀⠀⠀⠀⣿⣿⠀⠀⠀⠀⣿⣿⠀⠀⠀⣿⣿⠀⠀
⠀⢻⣿⡟⠛⠛⠛⢻⣿⡄⠀⠀⢻⣿⡄⠀⠀⠀⠀⢻⣿⡄⠀⠀⠀⠀⠀⢻⣿⡄⠀⠀⠻⠿⠿⠷⠀⠀⠀⣿⣿⠀⠀⠀⠀⣿⣿⠀⠀⠀⠀⣿⣿⠀⠀⠀⣿⣿⠀⠀
⠀⠘⣿⣧⠀⠀⠀⠘⣿⣧⠘⣿⣿⣿⣿⣿⣧⠘⣿⣿⣿⣿⣿⣧⠀⠀⠀⠘⣿⣧⠀⠀⠀⠀⠀⠀⠀⠀⠀⣿⣿⠀⠀⠀⠀⠻⣿⣿⣿⣿⣿⣿⠟⠀⣼⣿⣿⣿⣿⣧
";
const TITLE_COLOR: Color = Color::White;
const BANNER_COLOR: Color = Color::Rgb(149, 6, 6);
const BUTTON_LABELS: [&str; 4] = [
    // "Select a HIIT Schedule",
    "Go!",
    "Edit HIIT Schedules",
    "Options",
    "Quit",
];

pub enum SubMenuOption {
    // ScheduleSelection,
    Timer,
    ScheduleEditor,
    Options,
    Quit,
}

#[derive(Debug, Clone, Copy)]
enum State {
    Inactive,
    Active,
    Unavailable,
}

#[derive(Debug, Clone)]
pub struct Theme {
    fg: Color,
    bg: Color,
}
pub mod themes {
    use super::*;

    pub const INACTIVE: Theme = Theme {
        fg: Color::Black,
        bg: Color::White,
    };
    pub const ACTIVE: Theme = Theme {
        fg: Color::White,
        bg: Color::Red,
    };
    pub const UNAVAILABLE: Theme = Theme {
        fg: Color::White,
        bg: Color::DarkGray,
    };
}

#[derive(Debug, Clone)]
struct MainMenuButton<'a> {
    label: Line<'a>,
    theme: Theme,
}

impl<'a> MainMenuButton<'a> {
    pub fn new<T: Into<Line<'a>>>(label: T) -> Self {
        Self {
            label: label.into(),
            theme: themes::INACTIVE,
        }
    }
}

impl MainMenuButton<'_> {
    pub fn set_theme(&mut self, state: State) {
        self.theme = match state {
            State::Inactive => themes::INACTIVE,
            State::Active => themes::ACTIVE,
            State::Unavailable => themes::UNAVAILABLE,
        }
    }
}

impl Widget for &MainMenuButton<'_> {
    fn render(self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized,
    {
        buf.set_style(area, Style::new().bg(self.theme.bg).fg(self.theme.fg));

        // render the button label
        buf.set_line(
            area.x + 2,
            area.y + (area.height.saturating_sub(1)) / 2,
            &self.label,
            area.width,
        );
    }
}

#[derive(Debug)]
pub struct MainMenu {
    button_states: [State; BUTTON_LABELS.len()],
    pub active_index: usize,
}

impl MainMenu {
    pub fn new() -> Self {
        let mut button_states = [State::Inactive; BUTTON_LABELS.len()];
        let active_index = 0;
        button_states[active_index] = State::Active;

        // placeholder here, just to check UNAVAILABLE behaviour
        button_states[2] = State::Unavailable;

        Self {
            button_states,
            active_index,
        }
    }

    pub fn move_down(&mut self) {
        self.button_states[self.active_index] = State::Inactive;

        self.active_index = (self.active_index + 1) % self.button_states.len();
        while let State::Unavailable = self.button_states[self.active_index] {
            self.active_index = (self.active_index + 1) % self.button_states.len();
        }

        self.button_states[self.active_index] = State::Active;
    }

    pub fn move_up(&mut self) {
        self.button_states[self.active_index] = State::Inactive;

        self.active_index =
            (self.active_index + self.button_states.len() - 1) % self.button_states.len();
        while let State::Unavailable = self.button_states[self.active_index] {
            self.active_index =
                (self.active_index + self.button_states.len() - 1) % self.button_states.len();
        }

        self.button_states[self.active_index] = State::Active;
    }
}

impl Widget for &MainMenu {
    fn render(self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized,
    {
        // cut the area into vertical slices.
        let sections = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(6),
                Constraint::Length((BUTTON_LABELS.len() * 4) as u16),
            ])
            .flex(Flex::SpaceAround)
            .split(area);

        // title banner.
        let title_block = Block::default()
            .borders(Borders::NONE)
            .style(Style::default());

        let title = Paragraph::new(Text::styled(TITLE, Style::default().bold()))
            .block(title_block)
            .fg(TITLE_COLOR)
            .bg(BANNER_COLOR)
            .centered();

        // cut the main area into horizontal slices.
        let body_sections = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(30), Constraint::Percentage(40)])
            .flex(Flex::SpaceAround)
            .split(sections[1]);

        // main menu buttons.
        let button_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(3); BUTTON_LABELS.len()])
            .flex(Flex::SpaceAround);
        let button_rects: [Rect; BUTTON_LABELS.len()] = body_sections[0].layout(&button_layout);
        let mut buttons: [MainMenuButton; BUTTON_LABELS.len()] =
            array::from_fn(|i| MainMenuButton::new(BUTTON_LABELS[i]));
        for (button, state) in zip(&mut buttons, self.button_states) {
            button.set_theme(state);
        }

        // ratatui logo on the right side.
        let artblock = Block::default()
            .borders(Borders::NONE)
            .style(Style::default())
            .bg(Color::Blue);

        title.render(sections[0], buf);
        artblock.render(body_sections[1], buf);

        for (button, rect) in zip(buttons, button_rects) {
            button.render(rect, buf);
        }
    }
}
