use crate::app::CurrentScreen;
use crate::event::AppEvent;
use crate::screens::{
    event_handling::EventHandler,
    main_menu::{MainMenuScreen, SubMenuOption},
};
use color_eyre::eyre;
use crossterm::event::{KeyCode, KeyEvent};

fn handle_events(main_menu_screen: &mut MainMenuScreen, key_event: KeyEvent) -> Option<AppEvent> {
    match key_event.code {
        KeyCode::Esc | KeyCode::Char('q') => {
            return Some(AppEvent::Quit);
        }
        KeyCode::Char('k') | KeyCode::Up => {
            main_menu_screen.move_up();
            return None;
        }
        KeyCode::Char('j') | KeyCode::Down => {
            main_menu_screen.move_down();
            return None;
        }
        KeyCode::Char(' ') | KeyCode::Enter => match main_menu_screen.active_index {
            val if val == SubMenuOption::SessionSelect as usize => {
                return Some(AppEvent::SwitchScreenEvent(CurrentScreen::SessionSelect));
            }
            val if val == SubMenuOption::Options as usize => {
                todo!();
            }
            val if val == SubMenuOption::Quit as usize => {
                return Some(AppEvent::Quit);
            }
            _ => {
                panic!("self.active_index cannot fail to match a SubMenuOption.");
            }
        },
        _ => {
            return None;
        }
    }
}

impl EventHandler for MainMenuScreen {
    fn handle_events(&mut self, key_event: KeyEvent) -> eyre::Result<Option<AppEvent>> {
        Ok(handle_events(self, key_event))
    }
}
