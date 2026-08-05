pub mod event_handling;
pub mod ui;

#[derive(Debug)]
pub enum SubMenuOption {
    SessionSelect,
    Options,
    Quit,
}

#[derive(Debug)]
pub struct MainMenuScreen {
    selected_menu_option: SubMenuOption,
    pub show_hints: bool,
}

impl MainMenuScreen {
    pub fn new() -> Self {
        Self {
            selected_menu_option: SubMenuOption::SessionSelect,
            show_hints: false,
        }
    }

    pub fn select_next_menu_option(&mut self) {
        self.selected_menu_option = match self.selected_menu_option {
            SubMenuOption::SessionSelect => SubMenuOption::Options,
            SubMenuOption::Options => SubMenuOption::Quit,
            SubMenuOption::Quit => SubMenuOption::SessionSelect,
        }
    }

    pub fn select_previous_menu_option(&mut self) {
        self.selected_menu_option = match self.selected_menu_option {
            SubMenuOption::SessionSelect => SubMenuOption::Quit,
            SubMenuOption::Options => SubMenuOption::SessionSelect,
            SubMenuOption::Quit => SubMenuOption::Options,
        }
    }
}
