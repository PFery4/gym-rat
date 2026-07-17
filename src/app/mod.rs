use crate::{
    config::{Config, defaults::session::DEFAULT_SESSION_FILE_NAME},
    event::{AppEvent, Event, EventHandler},
    screens::{
        event_handling, main_menu::MainMenuScreen, session_select::SessionSelectScreen,
        timer::CountDownTimerScreen,
    },
    session::Session,
    sounds::{AudioEvent, AudioPlayer},
};
use color_eyre::eyre;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::DefaultTerminal;
use std::fs;

pub mod parse;
pub mod ui;

/// Application Screens.
#[derive(Clone, Debug)]
pub enum CurrentScreen {
    MainMenu,
    SessionSelect,
    CountDownTimer,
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
    pub current_screen: CurrentScreen,
    /// Main Menu Screen.
    pub main_menu_screen: MainMenuScreen,
    /// Session Selection Screen.
    pub session_select_screen: SessionSelectScreen,
    /// CountDown Timer Screen.
    pub countdown_timer_screen: Option<CountDownTimerScreen>,
    /// Event handler.
    pub events: EventHandler,
    /// Audio Player.
    pub audio_player: AudioPlayer,
}

impl App {
    /// Constructs a new instance of [`App`].
    pub fn new(config: Config) -> eyre::Result<Self> {
        let data_directory = config.get_dir_config().get_data_dir().to_path_buf();
        let default_session_file_path = config
            .get_dir_config()
            .get_config_dir()
            .join(DEFAULT_SESSION_FILE_NAME);
        let session_files = parse::list_valid_session_files(&data_directory)?;

        Ok(Self {
            running: true,
            show_hints: false,
            config,
            current_screen: CurrentScreen::MainMenu,
            main_menu_screen: MainMenuScreen::new(),
            session_select_screen: SessionSelectScreen::new(
                session_files,
                &data_directory,
                &default_session_file_path,
            ),
            countdown_timer_screen: None,
            events: EventHandler::new(),
            audio_player: AudioPlayer::new(),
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
                    AppEvent::SwitchScreenEvent(switch_screen_event) => {
                        self.current_screen = switch_screen_event
                    }
                    AppEvent::SetupSessionEvent(session_option) => match session_option {
                        Some(session_file) => {
                            let session_str = fs::read_to_string(session_file)?;
                            let session_doc = toml_edit::Document::<String>::parse(session_str)?;

                            let countdowntimerscreen = CountDownTimerScreen::new(
                                Session::try_from(session_doc.as_table())?,
                                self.config.get_app_config().init_delay_duration,
                                self.config.get_app_config().ff_rb_duration,
                            );

                            self.countdown_timer_screen = Some(countdowntimerscreen);
                            self.current_screen = CurrentScreen::CountDownTimer;
                        }
                        None => {
                            self.countdown_timer_screen = None;
                            self.current_screen = CurrentScreen::MainMenu;
                        }
                    },
                    AppEvent::ToggleHintsEvent => {
                        self.show_hints = !self.show_hints;
                        self.main_menu_screen.show_hints = self.show_hints;
                        self.session_select_screen.show_hints = self.show_hints;
                        if let Some(countdown_timer_screen) = &mut self.countdown_timer_screen {
                            countdown_timer_screen.show_hints = self.show_hints;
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
            KeyCode::Char('h' | 'H') if key_event.modifiers == KeyModifiers::CONTROL => {
                self.events.send(AppEvent::ToggleHintsEvent);
            }
            _ => {
                if let Some(app_event) = match self.current_screen {
                    CurrentScreen::MainMenu => event_handling::EventHandler::handle_events(
                        &mut self.main_menu_screen,
                        key_event,
                    ),
                    CurrentScreen::SessionSelect => event_handling::EventHandler::handle_events(
                        &mut self.session_select_screen,
                        key_event,
                    ),
                    CurrentScreen::CountDownTimer => event_handling::EventHandler::handle_events(
                        self.countdown_timer_screen
                            .as_mut()
                            .expect("Uninstantiated countdown_timer_screen!"),
                        key_event,
                    ),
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
        if let Some(countdowntimerscreen) = &mut self.countdown_timer_screen {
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
