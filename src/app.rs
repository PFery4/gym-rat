use crate::{event::{AppEvent, Event, EventHandler}, scheduler::{Scheduler, Set}, timer::{self, SimpleCountDownTimer, TimerEvent}};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::DefaultTerminal;
use tokio::time::Duration;

/// Application.
#[derive(Debug)]
pub struct App {
    /// Is the application running?
    pub running: bool,
    /// Event handler.
    pub events: EventHandler,
    /// Scheduler.
    pub scheduler: Scheduler,
    /// Timer.
    pub timer: SimpleCountDownTimer,
}

impl Default for App {
    fn default() -> Self {

        let sets = vec![
            Set::new("Work #1".to_string(), Duration::from_secs(3)),
            Set::new("Rest #2".to_string(), Duration::from_secs(2)),
            Set::new("Work #1".to_string(), Duration::from_secs(3)),
            Set::new("Rest #2".to_string(), Duration::from_secs(2)),
        ];

        let scheduler = Scheduler::new(sets);
        let timer_duration = scheduler.get_total_duration();

        Self {
            running: true,
            events: EventHandler::new(),
            scheduler: scheduler,
            timer: SimpleCountDownTimer::new(timer_duration),
        }
    }
}

impl App {
    /// Constructs a new instance of [`App`].
    pub fn new() -> Self {
        Self::default()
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
            KeyCode::Right => self.events.send(AppEvent::TimerEvent(TimerEvent::FastForward(timer::FF_RB_DURATION))),
            KeyCode::Left => self.events.send(AppEvent::TimerEvent(TimerEvent::RollBack(timer::FF_RB_DURATION))),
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
    }

    /// Set running to false to quit the application.
    pub fn quit(&mut self) {
        self.running = false;
    }
}