use crate::event::AppEvent;
use crate::screens::{event_handling::EventHandler, timer::CountDownTimerScreen};
use crate::timer::TimerEvent;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

impl EventHandler for CountDownTimerScreen {
    fn handle_events(&mut self, key_event: KeyEvent) -> Option<AppEvent> {
        match key_event.code {
            KeyCode::Char('c' | 'C') if key_event.modifiers == KeyModifiers::CONTROL => {
                return Some(AppEvent::Quit);
            }
            KeyCode::Backspace | KeyCode::Esc | KeyCode::Char('q') => {
                return Some(AppEvent::SetupSessionEvent(None));
            }
            KeyCode::Right => {
                self.timer
                    .handle_event(TimerEvent::FastForward(self.ff_rb_duration));
            }
            KeyCode::Left => {
                self.timer
                    .handle_event(TimerEvent::RollBack(self.ff_rb_duration));
            }
            KeyCode::Char(' ' | 'p') => {
                if self.timer.is_paused() {
                    self.timer.handle_event(TimerEvent::Resume);
                } else {
                    self.timer.handle_event(TimerEvent::Pause);
                };
            }
            KeyCode::Char('r') => {
                self.timer.handle_event(TimerEvent::Reset);
            }
            _ => {}
        }
        None
    }
}
