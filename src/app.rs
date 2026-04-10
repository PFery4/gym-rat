use crate::{
    config::{self, AppConfig},
    event::{AppEvent, Event, EventHandler},
    parse,
    scheduler::Scheduler,
    sounds::{AudioEvent, AudioPlayer},
    timer::{SimpleCountDownTimer, TimerEvent},
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::DefaultTerminal;

/// Application Screens.
#[derive(Clone, Debug)]
pub enum CurrentScreen {
    MainMenu,
    ScheduleSelection,
    Timer,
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
    /// Event handler.
    pub events: EventHandler,
    /// Scheduler.
    pub scheduler: Scheduler,
    /// Timer.
    pub timer: SimpleCountDownTimer,
    /// Audio Player.
    pub audio_player: AudioPlayer,
}

impl Default for App {
    fn default() -> Self {
        let config = AppConfig::default();
        let scheduler = parse::parse_schedule(&config.schedule)
            .expect("hardcoded default schedule should never fail.");
        let timer_duration = scheduler.get_total_duration();

        Self {
            running: true,
            config: config,
            current_screen: CurrentScreen::MainMenu,
            events: EventHandler::new(),
            scheduler: scheduler,
            timer: SimpleCountDownTimer::new(timer_duration),
            audio_player: AudioPlayer::new(),
        }
    }
}

impl App {
    /// Constructs a new instance of [`App`].
    pub fn new() -> Self {
        let config = config::parse_config_file();
        let scheduler = parse::parse_schedule(&config.schedule)
            .expect("we should get a valid schedule.");
        let timer_duration = scheduler.get_total_duration();

        Self {
            running: true,
            config: config,
            current_screen: CurrentScreen::MainMenu,
            events: EventHandler::new(),
            scheduler: scheduler,
            timer: SimpleCountDownTimer::new(timer_duration),
            audio_player: AudioPlayer::new(),
        }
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
                    AppEvent::TimerEvent(timer_event) => self.timer.handle_event(timer_event),
                    AppEvent::AudioEvent(audio_event) => self.audio_player.handle_event(audio_event),
                    AppEvent::SwitchScreenEvent(switch_screen_event) => {self.current_screen = switch_screen_event},
                },
            }
        }
        Ok(())
    }

    /// Handles the key events and updates the state of [`App`].
    pub fn handle_key_events(&mut self, key_event: KeyEvent) -> color_eyre::Result<()> {
        match key_event.code {
            KeyCode::Esc | KeyCode::Char('q') => self.events.send(AppEvent::Quit),
            KeyCode::Char('c' | 'C') if key_event.modifiers == KeyModifiers::CONTROL => {
                self.events.send(AppEvent::Quit)
            }
            KeyCode::Right => self.events.send(AppEvent::TimerEvent(TimerEvent::FastForward(self.config.ff_rb_duration))),
            KeyCode::Left => self.events.send(AppEvent::TimerEvent(TimerEvent::RollBack(self.config.ff_rb_duration))),
            KeyCode::Char(' ' | 'p') => {
                let event = if self.timer.is_paused() { 
                    AppEvent::TimerEvent(TimerEvent::Resume) 
                } else {
                    AppEvent::TimerEvent(TimerEvent::Pause)
                };
                self.events.send(event);
            }
            KeyCode::Char('r') => {self.events.send(AppEvent::TimerEvent(TimerEvent::Reset));}
            _ => {}
        }
        Ok(())
    }

    /// Handles the tick event of the terminal.
    ///
    /// The tick event is where you can update the state of your application with any logic that
    /// needs to be updated at a fixed frame rate. E.g. polling a server, updating an animation.
    pub fn tick(&mut self) {
        self.timer.update();
        let scheduler_changes_sets = self.scheduler.update(self.timer.get_elapsed_duration());

        if scheduler_changes_sets {
            let audio_event = AppEvent::AudioEvent(AudioEvent::PlaySound);
            self.events.send(audio_event);
        }

    }

    /// Set running to false to quit the application.
    pub fn quit(&mut self) {
        self.running = false;
    }
}