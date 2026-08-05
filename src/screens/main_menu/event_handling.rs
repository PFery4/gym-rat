use crate::event::{AppEvent, NewScreenEvent};
use crate::screens::{
    event_handling::KeyEventHandler,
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
            main_menu_screen.select_previous_menu_option();
            return None;
        }
        KeyCode::Char('j') | KeyCode::Down => {
            main_menu_screen.select_next_menu_option();
            return None;
        }
        KeyCode::Char(' ') | KeyCode::Enter => match main_menu_screen.selected_menu_option {
            SubMenuOption::SessionSelect => {
                return Some(AppEvent::SwitchScreenEvent(NewScreenEvent::SessionSelect));
            }
            SubMenuOption::Options => {
                todo!();
            }
            SubMenuOption::Quit => {
                return Some(AppEvent::Quit);
            }
        },
        _ => {
            return None;
        }
    }
}

impl KeyEventHandler for MainMenuScreen {
    fn handle_events(&mut self, key_event: KeyEvent) -> eyre::Result<Option<AppEvent>> {
        Ok(handle_events(self, key_event))
    }
}
