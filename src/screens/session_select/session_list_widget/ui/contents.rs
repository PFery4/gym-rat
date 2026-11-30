use ratatui::{
    layout::Constraint,
    style::Style,
    text::Line,
    widgets::{Cell, Paragraph, Row, Table},
};

use crate::{
    screens::session_select::session_list_widget::{
        SessionListWidget, SessionListWidgetMode, SessionListWidgetState, ui::layout,
    },
    session::session_file::SessionFile,
    ui,
};

pub mod prefix {
    pub const FIRST_ITEM: &str = "╭─";
    pub const MIDDLE_ITEM: &str = "├─";
    pub const LAST_ITEM: &str = "╰─";
    pub const ONLY_ITEM: &str = "╶─";

    pub const DEFAULT_UNSELECTED: &str = "╶─";
    pub const DEFAULT_SELECTED: &str = "╺━";
}

const DEFAULT_SESSION_DESCRIPTION: &str = "Default Session";
const DELETE_SESSION_MSG: &str = "Delete this session? (Press d again to confirm)";

impl<'a> SessionListWidget<'a> {
    pub fn get_session_list_prefixes<'b>(
        n_items: usize,
        first_prefix: &'b str,
        middle_prefix: &'b str,
        last_prefix: &'b str,
    ) -> Vec<&'b str> {
        match n_items {
            0 => {
                vec![]
            }
            1 => {
                vec![prefix::ONLY_ITEM]
            }
            _ => {
                let mut prefixes = (0..n_items).map(|_| middle_prefix).collect::<Vec<&str>>();
                prefixes[0] = first_prefix;
                prefixes[n_items - 1] = last_prefix;
                prefixes
            }
        }
    }

    fn get_session_list_row<'b>(
        session_file: &'b SessionFile,
        prefix: &'b str,
        row_width: u16,
        text_style: Style,
        prefix_style: Style,
    ) -> Row<'b> {
        Row::new(vec![
            Cell::from(Line::from(prefix)).style(prefix_style),
            Cell::from(Line::from(ui::trim_to_character_limit(
                session_file.get_session_title().get_title(),
                (row_width - layout::PREFIX_WIDTH - 1) as usize,
            )))
            .style(text_style),
        ])
    }

    pub fn get_session_list<'b>(
        session_files: &'b Vec<SessionFile>,
        prefixes: Vec<&'b str>,
        row_width: u16,
        text_style: Style,
        prefix_style: Style,
    ) -> Table<'b> {
        Table::new(
            std::iter::zip(session_files.iter(), prefixes.iter()).map(|(session_file, prefix)| {
                Self::get_session_list_row(
                    session_file,
                    prefix,
                    row_width,
                    text_style,
                    prefix_style,
                )
            }),
            [
                Constraint::Length(layout::PREFIX_WIDTH),
                Constraint::Fill(1),
            ],
        )
        .cell_highlight_style(Style::default().reversed())
    }

    pub fn get_default_session_button_prefix(state: &SessionListWidgetState) -> &'static str {
        match state.mode {
            SessionListWidgetMode::DefaultSession => prefix::DEFAULT_SELECTED,
            SessionListWidgetMode::BrowseSessionList => prefix::DEFAULT_UNSELECTED,
        }
    }

    pub fn get_default_session_button<'b>(
        prefix: &'b str,
        row_width: u16,
        text_style: Style,
        prefix_style: Style,
    ) -> Table<'b> {
        Table::new(
            [Row::new(vec![
                Cell::from(Line::from(prefix)).style(prefix_style),
                Cell::from(Line::from(ui::trim_to_character_limit(
                    DEFAULT_SESSION_DESCRIPTION,
                    (row_width - layout::PREFIX_WIDTH - 1) as usize,
                )))
                .style(text_style),
            ])],
            [
                Constraint::Length(layout::PREFIX_WIDTH),
                Constraint::Fill(1),
            ],
        )
        .cell_highlight_style(Style::default().reversed())
    }

    pub fn get_delete_session_popup_content() -> Paragraph<'static> {
        Paragraph::new(Line::from(DELETE_SESSION_MSG))
    }

    pub fn select_session(state: &mut SessionListWidgetState) {
        match state.mode {
            SessionListWidgetMode::BrowseSessionList => {}
            SessionListWidgetMode::DefaultSession => {}
        }
    }
}
