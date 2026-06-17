pub mod event_handling;
pub mod ui;

const SUB_MENU_OPTIONS: usize = 3;
pub enum SubMenuOption {
    SessionSelect,
    Options,
    Quit,
}

#[derive(Debug, Clone, Copy)]
enum State {
    Inactive,
    Active,
}

#[derive(Debug)]
pub struct MainMenuScreen {
    button_states: [State; SUB_MENU_OPTIONS],
    pub active_index: usize,
    pub show_hints: bool,
}

impl MainMenuScreen {
    pub fn new() -> Self {
        let mut button_states = [State::Inactive; SUB_MENU_OPTIONS];
        let active_index = 0;
        button_states[active_index] = State::Active;

        Self {
            button_states,
            active_index,
            show_hints: false,
        }
    }

    pub fn move_down(&mut self) {
        self.button_states[self.active_index] = State::Inactive;
        self.active_index = (self.active_index + 1) % self.button_states.len();
        self.button_states[self.active_index] = State::Active;
    }

    pub fn move_up(&mut self) {
        self.button_states[self.active_index] = State::Inactive;
        self.active_index =
            (self.active_index + self.button_states.len() - 1) % self.button_states.len();
        self.button_states[self.active_index] = State::Active;
    }
}
