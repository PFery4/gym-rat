use crate::event::AppEvent;
use color_eyre::eyre;
use crossterm::event::KeyEvent;

pub trait KeyEventHandler {
    fn handle_events(&mut self, key_event: KeyEvent) -> eyre::Result<Option<AppEvent>>;
}
