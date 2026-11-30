use crate::{event::{self, Event}, ui::dash};
use anyhow::Result;
use crossterm::event::{KeyCode, KeyEventKind};

#[derive(Default)]
pub struct App {
    pub running: bool,
    pub current_city: String,
    pub unit: TempUnit,
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum TempUnit {
    #[default]
    Celsius,
    Fahrenheit,
}

impl App {
    pub fn new() -> Self {
        Self {
            running: true,
            current_city: "Metz".to_string(),
            ..Default::default()
        }
    }

    pub fn update(&mut self, event: Event) {
        match event {
            Event::Key(key) if key.kind == KeyEventKind::Press => match key.code {
                KeyCode::Char('q') => {
                    self.running = false;
                }
                KeyCode::Char('u') => {
                    self.unit = match self.unit {
                        TempUnit::Celsius => TempUnit::Fahrenheit,
                        TempUnit::Fahrenheit => TempUnit::Celsius,
                    };
                }
                _ => {}
            },
            _ => {}
        }
    }

    pub fn run(&mut self, terminal: &mut ratatui::DefaultTerminal) -> Result<()> {
        let events = event::EventHandler::new();

        while self.running {
            terminal.draw(|frame| {
                dash::render(frame, &self);
            })?;

            let event = events.next()?;
            self.update(event);
        }

        Ok(())
    }
}
