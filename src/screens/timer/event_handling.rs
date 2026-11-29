use crate::event::{AppEvent, NewScreenEvent};
use crate::screens::{event_handling::KeyEventHandler, timer::CountDownTimerScreen};
use crate::time::timer::TimerEvent;
use color_eyre::eyre;
use crossterm::event::{KeyCode, KeyEvent};

fn handle_events(
    countdown_timer_screen: &mut CountDownTimerScreen,
    key_event: KeyEvent,
) -> Option<AppEvent> {
    match key_event.code {
        KeyCode::Esc | KeyCode::Char('q') => {
            return Some(AppEvent::SwitchScreenEvent(NewScreenEvent::SessionSelect));
        }
        KeyCode::Char('l') | KeyCode::Right => {
            let ff_duration = countdown_timer_screen.app_config.ff_rb_duration;
            countdown_timer_screen
                .get_mut_current_timer()
                .handle_event(TimerEvent::FastForward(ff_duration));
            return None;
        }
        KeyCode::Char('h') | KeyCode::Left => {
            let rb_duration = countdown_timer_screen.app_config.ff_rb_duration;
            countdown_timer_screen
                .get_mut_current_timer()
                .handle_event(TimerEvent::RollBack(rb_duration));
            return None;
        }
        KeyCode::Char(' ' | 'p') => {
            if countdown_timer_screen.get_current_timer().is_paused() {
                countdown_timer_screen
                    .get_mut_current_timer()
                    .handle_event(TimerEvent::Resume);
            } else {
                countdown_timer_screen
                    .get_mut_current_timer()
                    .handle_event(TimerEvent::Pause);
            };
            return None;
        }
        KeyCode::Char('r') => {
            countdown_timer_screen.timer.handle_event(TimerEvent::Pause);
            countdown_timer_screen.timer.handle_event(TimerEvent::Reset);

            countdown_timer_screen.instantiate_initial_delay_timer();
            return None;
        }
        _ => {
            return None;
        }
    };
}

impl<'a> KeyEventHandler for CountDownTimerScreen<'a> {
    fn handle_events(&mut self, key_event: KeyEvent) -> eyre::Result<Option<AppEvent>> {
        Ok(handle_events(self, key_event))
    }
}
