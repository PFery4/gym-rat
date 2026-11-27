use crate::{
    config::Config,
    event::{AppEvent, Event, EventHandler, NewScreenEvent},
    screens::{
        event_handling::KeyEventHandler, session_select::SessionSelectScreen,
        timer::CountDownTimerScreen,
    },
    sounds::{AudioEvent, AudioPlayer},
    ui::colour_scheme::ColourScheme,
};
use color_eyre::eyre;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::DefaultTerminal;

pub mod ui;

/// Application Screens.
#[derive(Debug)]
pub enum Screen<'a> {
    SessionSelect(SessionSelectScreen<'a>),
    CountDownTimer(CountDownTimerScreen),
}

/// Application.
#[derive(Debug)]
pub struct App<'a> {
    /// Is the application running?
    pub running: bool,
    /// Should command hints be displayed?
    pub show_hints: bool,
    /// Configurations.
    pub config: &'a Config,
    /// Current Screen.
    pub screen: Screen<'a>,
    /// Event handler.
    pub events: EventHandler,
    /// Audio Player.
    pub audio_player: AudioPlayer,
    /// Colour Scheme.
    pub colour_scheme: ColourScheme,
}

impl<'a> App<'a> {
    /// Constructs a new instance of [`App`].
    pub fn try_new(config: &'a Config) -> eyre::Result<Self> {
        let screen = Screen::SessionSelect(SessionSelectScreen::try_new(
            config.get_dir_config(),
            &config.get_app_config().colour_config,
        )?);
        let events = EventHandler::new(config.get_app_config());
        let audio_player = AudioPlayer::try_from(&config.get_app_config().sound_config)?;
        let colour_scheme = ColourScheme::try_from(&config.get_app_config().colour_config)?;

        Ok(Self {
            running: true,
            show_hints: false,
            config,
            screen,
            events,
            audio_player,
            colour_scheme,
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
                        NewScreenEvent::SessionSelect => {
                            self.screen = Screen::SessionSelect(SessionSelectScreen::try_new(
                                self.config.get_dir_config(),
                                &self.config.get_app_config().colour_config,
                            )?)
                        }
                        NewScreenEvent::TimerFrom(session) => {
                            let countdowntimerscreen = CountDownTimerScreen::new(
                                session,
                                self.config.get_app_config(),
                                &ColourScheme::try_from(
                                    &self.config.get_app_config().colour_config,
                                )?,
                            );
                            self.screen = Screen::CountDownTimer(countdowntimerscreen);
                        }
                    },
                    AppEvent::ToggleHintsEvent => {
                        self.show_hints = !self.show_hints;

                        match &mut self.screen {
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
                if let Some(app_event) = match &mut self.screen {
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
        if let Screen::CountDownTimer(countdowntimerscreen) = &mut self.screen {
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
