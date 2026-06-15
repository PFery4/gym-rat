use crate::{
    screens::timer::ui::readable_duration,
    session::{Session, time_period::TimePeriod},
};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::Style,
    text::Text,
    widgets::{Block, List, Paragraph, Widget},
};

pub struct SessionDisplayWidget<'a> {
    session: &'a Session,
}

impl<'a> SessionDisplayWidget<'a> {
    pub fn new(session: &'a Session) -> Self {
        Self { session }
    }
}

impl<'a> Widget for &SessionDisplayWidget<'a> {
    fn render(self, area: Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        // First Section: Displaying the Sets
        let mut preamble_paragraph = String::new();
        // the optional start_set is displayed on the first line
        if let Some(set) = self.session.get_start_set() {
            preamble_paragraph.push_str(&format!(
                "Starting with:\t\t{} ({})\n",
                set.get_name(),
                readable_duration(set.get_total_duration())
            ));
        }

        // the sets are then displayed as a list
        preamble_paragraph.push_str("Sets:");
        let preamble_block = Block::default();
        let preamble_paragraph = Paragraph::new(Text::styled(preamble_paragraph, Style::default()))
            .block(preamble_block);

        let session_sets_lines: Vec<String> = self
            .session
            .get_setblock()
            .get_sets()
            .iter()
            .map(|item| {
                format!(
                    "{} ({})",
                    item.get_name(),
                    readable_duration(item.get_total_duration())
                )
            })
            .collect();
        let sets_list = List::new(session_sets_lines);

        // after the sets, the optional end_set is displayed
        let mut postscript_paragraph = String::new();
        if let Some(set) = self.session.get_end_set() {
            postscript_paragraph.push_str(&format!(
                "Ending with:\t\t{} ({})",
                set.get_name(),
                readable_duration(set.get_total_duration())
            ));
        }
        let postscript_block = Block::default();
        let postscript_paragraph =
            Paragraph::new(Text::styled(postscript_paragraph, Style::default()))
                .block(postscript_block);

        // Second Section: Displaying the Modifiers
        // the modifiers block is displayed at the bottom of the area, showing repeat intermission
        let mut modifiers_paragraph = String::new();
        modifiers_paragraph.push_str(&format!(
            "Repeat Sets {} {}.\n",
            self.session.get_setblock().get_repeat(),
            if self.session.get_setblock().get_repeat() > 1 {
                "times"
            } else {
                "time"
            }
        ));

        let intermission_string = match self.session.get_setblock().get_intermission() {
            Some(set) => &format!(
                "Buffer in between Sets: {} ({})",
                set.get_name(),
                readable_duration(set.get_total_duration())
            ),
            None => "No Buffer in between Sets.",
        };
        modifiers_paragraph.push_str(intermission_string);
        let modifiers_block = Block::default();
        let modifiers_paragraph =
            Paragraph::new(Text::styled(modifiers_paragraph, Style::default()))
                .block(modifiers_block);

        // Third Section: Summary Information
        // the last line at the bottom shows summary info: # of sets, and total time
        let footer_paragraph = format!(
            "# of Sets: {}\t\tTotal Duration: {}",
            self.session.get_total_amount_of_sets(),
            readable_duration(self.session.get_total_duration())
        );

        let sections = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(2),
                Constraint::Fill(1),
                Constraint::Length(1),
                Constraint::Length(2),
                Constraint::Length(1),
            ])
            .split(area);

        preamble_paragraph.render(sections[0], buf);
        Widget::render(sets_list, sections[1], buf);
        postscript_paragraph.render(sections[2], buf);
        modifiers_paragraph.render(sections[3], buf);
        footer_paragraph.render(sections[4], buf);
    }
}
