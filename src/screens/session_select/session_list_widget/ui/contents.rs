use ratatui::{
    style::{Color, Modifier, Style},
    symbols::merge::MergeStrategy,
    text::Line,
    widgets::{Block, BorderType, Borders, List, Padding, Paragraph},
};

use crate::{
    screens::session_select::session_list_widget::{SessionListWidget, ui::layout},
    session::session_file::{SessionFile, SessionFileID},
};

const DELETE_SESSION_MSG: &str = "Delete this session? (Press d again to confirm)";

impl SessionListWidget {
    pub fn get_session_list<'a>(session_files: &'a Vec<SessionFile>) -> List<'a> {
        List::new(
            session_files
                .iter()
                .map(|session_file| match session_file.get_id() {
                    SessionFileID::CustomSessionFile(title) => title.get_title(),
                    SessionFileID::DefaultSessionFile => "Default Session File",
                })
                .collect::<Vec<&str>>(),
        )
        .style(Color::White)
        .highlight_style(Modifier::REVERSED)
        .highlight_symbol("> ")
    }

    pub fn get_delete_session_popup_content() -> Paragraph<'static> {
        Paragraph::new(Line::from(DELETE_SESSION_MSG))
    }

    pub fn get_block() -> Block<'static> {
        Block::default()
            .border_style(Style::default())
            .border_type(BorderType::Rounded)
            .borders(Borders::ALL)
            .merge_borders(MergeStrategy::Fuzzy)
            .padding(Padding::horizontal(layout::BLOCK_HORIZONTAL_PADDING))
    }
}
