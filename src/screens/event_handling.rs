use crate::event::AppEvent;
use crossterm::event::KeyEvent;

pub trait EventHandler {
    fn handle_events(&mut self, key_event: KeyEvent) -> Option<AppEvent>;
}
