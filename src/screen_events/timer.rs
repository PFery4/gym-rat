use crate::app::App;
use crate::event::AppEvent;
use crate::timer::TimerEvent;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

impl App {
    pub fn handle_timer_screen_events(&mut self, key_event: KeyEvent) -> Option<AppEvent> {
        match key_event.code {
            KeyCode::Char('c' | 'C') if key_event.modifiers == KeyModifiers::CONTROL => {
                return Some(AppEvent::Quit);
            }
            KeyCode::Right => {
                return Some(AppEvent::TimerEvent(TimerEvent::FastForward(
                    self.config.ff_rb_duration,
                )));
            }
            KeyCode::Left => {
                return Some(AppEvent::TimerEvent(TimerEvent::RollBack(
                    self.config.ff_rb_duration,
                )));
            }
            KeyCode::Char(' ' | 'p') => {
                if self.timer.is_paused() {
                    return Some(AppEvent::TimerEvent(TimerEvent::Resume));
                } else {
                    return Some(AppEvent::TimerEvent(TimerEvent::Pause));
                };
            }
            KeyCode::Char('r') => {
                return Some(AppEvent::TimerEvent(TimerEvent::Reset));
            }
            _ => {}
        }
        None
    }
}
