use color_eyre::eyre;
use ratatui::{
    layout::{Constraint, Direction, Flex, Layout},
    style::{Color, Modifier, Style, Stylize},
    text::Text,
    widgets::{Block, Borders, List, ListState, Paragraph, StatefulWidget, Widget},
};
use std::{fs, path::PathBuf};

const TITLE: &str = "
⣴⣿⣿⣿⣿⣿⣿⣦⠀⣴⣿⣿⣿⣿⣿⣿⡟⠀⣴⣿⠀⠀⠀⠀⠀⠀⠀⣴⣿⣿⣿⣿⣿⣿⡟⠀⣴⣿⣿⣿⣿⣿⣿⣦⠀⢻⣿⣿⣿⣿⣿⣿⡟
⣿⣿⣤⣤⣤⣤⣤⣄⠀⣿⣿⣤⣤⣤⣤⣤⠀⠀⣿⣿⠀⠀⠀⠀⠀⠀⠀⣿⣿⣤⣤⣤⣤⣤⠀⠀⣿⣿⠀⠀⠀⠀⠛⠛⠀⠀⠀⠀⣿⣿⠀⠀⠀
⠙⠛⠛⠛⠛⠛⣿⣿⠀⣿⣿⠛⠛⠛⠛⠛⠀⠀⣿⣿⠀⠀⠀⠀⠀⠀⠀⣿⣿⠛⠛⠛⠛⠛⠀⠀⣿⣿⠀⠀⠀⠀⣤⣤⠀⠀⠀⠀⣿⣿⠀⠀⠀
⠻⣿⣿⣿⣿⣿⣿⠟⠀⠻⣿⣿⣿⣿⣿⣿⣧⠀⣿⣿⣿⣿⣿⣿⣿⣧⠀⠻⣿⣿⣿⣿⣿⣿⣧⠀⠻⣿⣿⣿⣿⣿⣿⠟⠀⠀⠀⠀⣿⣿⠀⠀⠀
";
const TITLE_COLOR: Color = Color::White;
const BANNER_COLOR: Color = Color::Rgb(149, 6, 6);

#[derive(Debug)]
pub struct ScheduleSelectionScreen {
    pub schedule_files: Vec<PathBuf>,
    pub list_state: ListState,
}

impl ScheduleSelectionScreen {
    pub fn new(schedule_files: Vec<PathBuf>) -> Self {
        Self {
            schedule_files,
            list_state: ListState::default().with_selected(Some(0)),
        }
    }
}

impl StatefulWidget for &ScheduleSelectionScreen {
    type State = ListState;

    fn render(
        self,
        area: ratatui::prelude::Rect,
        buf: &mut ratatui::prelude::Buffer,
        state: &mut Self::State,
    ) {
        // cut the area into vertical slices.
        let sections = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(6), Constraint::Length(30)])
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

        // list of schedules.
        let schedule_items: Vec<&str> = self
            .schedule_files
            .iter()
            .map(|item| item.file_stem().unwrap().to_str().unwrap())
            .collect();
        let schedule_list = List::new(schedule_items)
            .style(Color::White)
            .highlight_style(Modifier::REVERSED)
            .highlight_symbol("> ");

        // displayed schedule.
        let schedule_info_block = Block::default()
            .borders(Borders::NONE)
            .style(Style::default());
        let selected_file = &self.schedule_files[self.list_state.selected().unwrap()];
        let schedule_contents = fs::read_to_string(selected_file).unwrap();
        let schedule_table = schedule_contents.parse::<toml::Table>().unwrap();
        let schedule_info = Paragraph::new(Text::styled(
            display_session(schedule_table).unwrap(),
            Style::default(),
        ))
        .block(schedule_info_block)
        .fg(Color::White)
        .bg(Color::DarkGray);

        title.render(sections[0], buf);
        StatefulWidget::render(schedule_list, body_sections[0], buf, state);
        schedule_info.render(body_sections[1], buf);
    }
}

fn display_session(session_table: toml::Table) -> eyre::Result<String> {
    let mut session_display = String::new();
    let Some(toml::Value::Table(contents_table)) = session_table.get("session") else {
        return Err(eyre::eyre!(
            "Incorrect file structure: the session `toml` file should \
            contain a Table named `session` at the root.\n\n{session_table:?}"
        ));
    };
    let Some(toml::Value::Array(arr)) = contents_table.get("sets") else {
        return Err(eyre::eyre!(
            "Incorrect file structure: the `session` Table stored within the `toml` file should \
            contain an Array named `sets`.\n\n{contents_table:?}"
        ));
    };

    fn recursively_build_session_display<'display, 'array>(
        session_display: &'display mut String,
        session_array: &'array toml::value::Array,
        mut tabs: usize,
    ) -> (&'display mut String, &'array toml::value::Array, usize) {
        for elem in session_array {
            match elem {
                toml::Value::Table(table) => {
                    let (name, duration) = table.iter().next().unwrap();
                    let duration = duration.as_integer().unwrap();
                    let line = format!("- {name:pad$}: {duration} s\n", pad = 30 - 4 * tabs);
                    session_display.push_str(&"    ".repeat(tabs));
                    session_display.push_str(&line);
                }
                toml::Value::Integer(int) => {
                    let line = format!("- {int}x:\n");
                    session_display.push_str(&"    ".repeat(tabs));
                    session_display.push_str(&line);
                    tabs += 1;
                }
                toml::Value::Array(array) => {
                    recursively_build_session_display(session_display, array, tabs);
                }
                _ => {
                    panic!();
                }
            }
        }
        tabs = tabs.saturating_sub(1);

        (session_display, session_array, tabs)
    }

    recursively_build_session_display(&mut session_display, arr, 0);

    Ok(session_display)
}
