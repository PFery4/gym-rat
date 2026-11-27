use crate::event::{AppEvent, NewScreenEvent};
use crate::screens::{event_handling::KeyEventHandler, timer::CountDownTimerScreen};
use crate::time::timer::TimerEvent;
use color_eyre::eyre;
use crossterm::event::{KeyCode, KeyEvent};

fn handle_events(
    countdown_timer_screen: &mut CountDownTimerScreen,
    key_event: KeyEvent,
) -> Option<AppEvent> {
    let timer = match &mut countdown_timer_screen.initial_delay_timer {
        Some(timr) => timr,
        None => &mut countdown_timer_screen.timer,
    };

    match key_event.code {
        KeyCode::Esc | KeyCode::Char('q') => {
            return Some(AppEvent::SwitchScreenEvent(NewScreenEvent::SessionSelect));
        }
        KeyCode::Char('l') | KeyCode::Right => {
            timer.handle_event(TimerEvent::FastForward(
                countdown_timer_screen.ff_rb_duration,
            ));
            return None;
        }
        KeyCode::Char('h') | KeyCode::Left => {
            timer.handle_event(TimerEvent::RollBack(countdown_timer_screen.ff_rb_duration));
            return None;
        }
        KeyCode::Char(' ' | 'p') => {
            if timer.is_paused() {
                timer.handle_event(TimerEvent::Resume);
            } else {
                timer.handle_event(TimerEvent::Pause);
            };
            return None;
        }
        KeyCode::Char('r') => {
            timer.handle_event(TimerEvent::Reset);
            return None;
        }
        _ => {
            return None;
        }
    };
}

impl KeyEventHandler for CountDownTimerScreen {
    fn handle_events(&mut self, key_event: KeyEvent) -> eyre::Result<Option<AppEvent>> {
        Ok(handle_events(self, key_event))
    }
}
