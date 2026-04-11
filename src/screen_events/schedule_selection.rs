use crate::app::App;
use crossterm::event::KeyEvent;

impl App {
    pub fn handle_schedule_selection_screen_events(
        &mut self,
        key_event: KeyEvent,
    ) -> color_eyre::Result<()> {
        dbg!(key_event);
        todo!();
        // match key_event.code {
        //     _ => {}
        // }
        // Ok(())
    }
}
