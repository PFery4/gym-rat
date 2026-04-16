use crate::app::CurrentScreen;
use crate::event::AppEvent;
use crate::ui::main_menu::MainMenuScreen;
use crate::ui::main_menu::SubMenuOption;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

impl MainMenuScreen {
    pub fn handle_events(&mut self, key_event: KeyEvent) -> Option<AppEvent> {
        match key_event.code {
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('c' | 'C')
                if key_event.modifiers == KeyModifiers::CONTROL =>
            {
                return Some(AppEvent::Quit);
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.move_up();
            }
            KeyCode::Char('j') | KeyCode::Down => {
                self.move_down();
            }
            KeyCode::Char(' ') | KeyCode::Enter => match self.active_index {
                val if val == SubMenuOption::ScheduleSelection as usize => {
                    return Some(AppEvent::SwitchScreenEvent(
                        CurrentScreen::ScheduleSelection,
                    ));
                }
                val if val == SubMenuOption::ScheduleEditor as usize => {
                    todo!();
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
            _ => {}
        }
        None
    }
}
