use crate::{
    config::{self, AppConfig},
    event::{AppEvent, Event, EventHandler},
    screens::{
        main_menu::MainMenuScreen, session_select::ScheduleSelectionScreen,
        timer::CountDownTimerScreen,
    },
    session::{self, Session},
    sounds::{AudioEvent, AudioPlayer},
};
use color_eyre::eyre;
use crossterm::event::KeyEvent;
use ratatui::DefaultTerminal;
use std::fs;
use toml;

pub mod ui;

/// Application Screens.
#[derive(Clone, Debug)]
pub enum CurrentScreen {
    MainMenu,
    ScheduleSelection,
    CountDownTimer,
}

/// Application.
#[derive(Debug)]
pub struct App {
    /// Is the application running?
    pub running: bool,
    /// Configurations.
    pub config: AppConfig,
    /// Current Screen.
    pub current_screen: CurrentScreen,
    /// Main Menu Screen.
    pub main_menu_screen: MainMenuScreen,
    /// Schedule Selection Screen.
    pub schedule_select_screen: ScheduleSelectionScreen,
    /// CountDown Timer Screen.
    pub countdown_timer_screen: Option<CountDownTimerScreen>,
    /// Event handler.
    pub events: EventHandler,
    /// Audio Player.
    pub audio_player: AudioPlayer,
}

impl App {
    /// Constructs a new instance of [`App`].
    pub fn new() -> eyre::Result<Self> {
        let config = config::parse_config_file()?;
        let schedule_files = session::parse::list_valid_schedule_files()?;

        Ok(Self {
            running: true,
            config: config,
            current_screen: CurrentScreen::MainMenu,
            main_menu_screen: MainMenuScreen::new(),
            schedule_select_screen: ScheduleSelectionScreen::new(schedule_files),
            countdown_timer_screen: None,
            events: EventHandler::new(),
            audio_player: AudioPlayer::new(),
        })
    }

    /// Run the application's main loop.
    pub async fn run(mut self, mut terminal: DefaultTerminal) -> color_eyre::Result<()> {
        while self.running {
            terminal.draw(|frame| frame.render_widget(&self, frame.area()))?;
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
                    AppEvent::SetupScheduleEvent(schedule_option) => match schedule_option {
                        Some(schedule_file) => {
                            let schedule_str = fs::read_to_string(schedule_file)?;
                            let mut schedule_table = schedule_str.parse::<toml::Table>()?;
                            let scheduler = Session::try_from(&mut schedule_table)?;
                            let countdowntimerscreen =
                                CountDownTimerScreen::new(scheduler, self.config.ff_rb_duration);

                            self.countdown_timer_screen = Some(countdowntimerscreen);
                            self.current_screen = CurrentScreen::CountDownTimer;
                        }
                        None => {
                            self.countdown_timer_screen = None;
                            self.current_screen = CurrentScreen::MainMenu;
                        }
                    },
                },
            }
        }
        Ok(())
    }

    /// Handles the key events and updates the state of [`App`].
    pub fn handle_key_events(&mut self, key_event: KeyEvent) -> color_eyre::Result<()> {
        if let Some(app_event) = match self.current_screen {
            CurrentScreen::MainMenu => self.main_menu_screen.handle_events(key_event),
            CurrentScreen::ScheduleSelection => {
                self.schedule_select_screen.handle_events(key_event)
            }
            CurrentScreen::CountDownTimer => self
                .countdown_timer_screen
                .as_mut()
                .expect("Uninstantiated countdown_timer_screen!")
                .handle_events(key_event),
        } {
            self.events.send(app_event);
        }
        Ok(())
    }

    /// Handles the tick event of the terminal.
    ///
    /// The tick event is where you can update the state of your application with any logic that
    /// needs to be updated at a fixed frame rate. E.g. polling a server, updating an animation.
    pub fn tick(&mut self) {
        if let Some(countdowntimerscreen) = &mut self.countdown_timer_screen {
            let scheduler_changes_sets = countdowntimerscreen.tick();

            if scheduler_changes_sets {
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
