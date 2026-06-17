use crate::event::AppEvent;
use crate::screens::{event_handling::EventHandler, timer::CountDownTimerScreen};
use crate::timer::TimerEvent;
use crossterm::event::{KeyCode, KeyEvent};

impl EventHandler for CountDownTimerScreen {
    fn handle_events(&mut self, key_event: KeyEvent) -> Option<AppEvent> {
        let timer = match &mut self.initial_delay_timer {
            Some(timr) => timr,
            None => &mut self.timer,
        };

        match key_event.code {
            KeyCode::Char('h') => {
                return Some(AppEvent::ToggleHintsEvent);
            }
            KeyCode::Backspace | KeyCode::Esc | KeyCode::Char('q') => {
                return Some(AppEvent::SetupSessionEvent(None));
            }
            KeyCode::Right => {
                timer.handle_event(TimerEvent::FastForward(self.ff_rb_duration));
            }
            KeyCode::Left => {
                timer.handle_event(TimerEvent::RollBack(self.ff_rb_duration));
            }
            KeyCode::Char(' ' | 'p') => {
                if timer.is_paused() {
                    timer.handle_event(TimerEvent::Resume);
                } else {
                    timer.handle_event(TimerEvent::Pause);
                };
            }
            KeyCode::Char('r') => {
                timer.handle_event(TimerEvent::Reset);
            }
            _ => {}
        }
        None
    }
}
