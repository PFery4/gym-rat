use crate::{
    config::Config,
    event::{AppEvent, Event, EventHandler, NewScreenEvent},
    screens::{
        event_handling::KeyEventHandler, main_menu::MainMenuScreen,
        session_select::SessionSelectScreen, timer::CountDownTimerScreen,
    },
    session::Session,
    sounds::{AudioEvent, AudioPlayer},
};
use color_eyre::eyre;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::DefaultTerminal;

pub mod parse;
pub mod ui;

/// Application Screens.
#[derive(Debug)]
pub enum Screen {
    MainMenu(MainMenuScreen),
    SessionSelect(SessionSelectScreen),
    CountDownTimer(CountDownTimerScreen),
}

/// Application.
#[derive(Debug)]
pub struct App {
    /// Is the application running?
    pub running: bool,
    /// Should command hints be displayed?
    pub show_hints: bool,
    /// Configurations.
    pub config: Config,
    /// Current Screen.
    pub current_screen: Screen,
    /// Event handler.
    pub events: EventHandler,
    /// Audio Player.
    pub audio_player: AudioPlayer,
}

impl App {
    /// Constructs a new instance of [`App`].
    pub fn try_new(config: Config) -> eyre::Result<Self> {
        let app_config = config.get_app_config().clone();
        let sound_config = config.get_app_config().sound_config.clone();

        Ok(Self {
            running: true,
            show_hints: false,
            config,
            current_screen: Screen::MainMenu(MainMenuScreen::new()),
            events: EventHandler::new(&app_config),
            audio_player: AudioPlayer::try_new(&sound_config)?,
        })
    }

    /// Run the application's main loop.
    pub async fn run(mut self, mut terminal: DefaultTerminal) -> color_eyre::Result<()> {
        while self.running {
            terminal.draw(|frame| frame.render_widget(&mut self, frame.area()))?;
            match self.events.next().await? {
                Event::Tick => self.tick(),
                Event::Crossterm(event) => match event {
                    crossterm::event::Event::Key(key_event)
                        if key_event.kind == crossterm::event::KeyEventKind::Press =>
                    {
                        self.handle_key_events(key_event)?
                    }
                    _ => {}
                },
                Event::App(app_event) => match app_event {
                    AppEvent::Quit => self.quit(),
                    AppEvent::AudioEvent(audio_event) => {
                        self.audio_player.handle_event(audio_event)
                    }
                    AppEvent::SwitchScreenEvent(new_screen_event) => match new_screen_event {
                        NewScreenEvent::MainMenu => {
                            self.current_screen = Screen::MainMenu(MainMenuScreen::new())
                        }
                        NewScreenEvent::SessionSelect => {
                            self.current_screen = Screen::SessionSelect(
                                SessionSelectScreen::try_new(self.config.get_dir_config())?,
                            )
                        }
                        NewScreenEvent::TimerFrom(session_file) => {
                            let countdowntimerscreen = CountDownTimerScreen::new(
                                Session::try_from(session_file.as_path())?,
                                self.config.get_app_config().init_delay_duration,
                                self.config.get_app_config().ff_rb_duration,
                            );
                            self.current_screen = Screen::CountDownTimer(countdowntimerscreen);
                        }
                    },
                    AppEvent::ToggleHintsEvent => {
                        self.show_hints = !self.show_hints;

                        match &mut self.current_screen {
                            Screen::MainMenu(main_menu_screen) => {
                                main_menu_screen.show_hints = self.show_hints
                            }
                            Screen::SessionSelect(session_select_screen) => {
                                session_select_screen.show_hints = self.show_hints
                            }
                            Screen::CountDownTimer(countdown_timer_screen) => {
                                countdown_timer_screen.show_hints = self.show_hints
                            }
                        }
                    }
                },
            }
        }
        Ok(())
    }

    /// Handles the key events and updates the state of [`App`].
    pub fn handle_key_events(&mut self, key_event: KeyEvent) -> color_eyre::Result<()> {
        match key_event.code {
            KeyCode::Char('c' | 'C') if key_event.modifiers == KeyModifiers::CONTROL => {
                self.events.send(AppEvent::Quit);
            }
            KeyCode::F(1) if key_event.modifiers == KeyModifiers::SHIFT => {
                self.events.send(AppEvent::ToggleHintsEvent);
            }
            _ => {
                if let Some(app_event) = match &mut self.current_screen {
                    Screen::MainMenu(main_menu_screen) => {
                        main_menu_screen.handle_events(key_event)?
                    }
                    Screen::SessionSelect(session_select_screen) => {
                        session_select_screen.handle_events(key_event)?
                    }
                    Screen::CountDownTimer(countdown_timer_screen) => {
                        countdown_timer_screen.handle_events(key_event)?
                    }
                } {
                    self.events.send(app_event);
                }
            }
        }
        Ok(())
    }

    /// Handles the tick event of the terminal.
    ///
    /// The tick event is where you can update the state of your application with any logic that
    /// needs to be updated at a fixed frame rate. E.g. polling a server, updating an animation.
    pub fn tick(&mut self) {
        if let Screen::CountDownTimer(countdowntimerscreen) = &mut self.current_screen {
            let session_changes_sets = countdowntimerscreen.tick();

            if session_changes_sets {
                let audio_event = AppEvent::AudioEvent(AudioEvent::PlaySound);
                self.events.send(audio_event);
            }
        }
    }

    /// Set running to false to quit the application.
    pub fn quit(&mut self) {
        self.running = false;
    }
}
