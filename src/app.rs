use core::fmt;

use crate::{
    event::{self, Event},
    ui,
};
use anyhow::Result;
use crossterm::event::{KeyCode, KeyEventKind};

#[derive(Default)]
pub struct App {
    pub name: String,
    pub version: String,
    pub running: bool,
    pub unit: TempUnit,
    pub current_city: String,
    pub city_input: String,
    pub is_editing: bool,
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum TempUnit {
    #[default]
    Celsius,
    Fahrenheit,
}

impl fmt::Display for TempUnit {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TempUnit::Celsius => write!(f, "°C"),
            TempUnit::Fahrenheit => write!(f, "°F"),
        }
    }
}

impl App {
    pub fn new() -> Self {
        Self {
            running: true,
            name: env!("CARGO_PKG_NAME").to_owned(),
            version: env!("CARGO_PKG_VERSION").to_owned(),
            ..Default::default()
        }
    }

    pub fn update(&mut self, event: Event) {
        match event {
            Event::Key(key) if key.kind == KeyEventKind::Press => {
                if self.is_editing {
                    match key.code {
                        KeyCode::Enter => {
                            if !self.city_input.trim().is_empty() {
                                self.current_city = self.city_input.trim().to_string();
                            }

                            self.is_editing = false;
                        }

                        KeyCode::Esc => {
                            //self.city_input.clear();
                            self.is_editing = false;
                        }

                        KeyCode::Backspace => {
                            self.city_input.pop();
                        }

                        KeyCode::Char(c) => {
                            self.city_input.push(c);
                        }

                        _ => {}
                    }

                    return;
                }

                match key.code {
                    KeyCode::Char('q') => {
                        self.running = false;
                    }

                    KeyCode::Char('u') => {
                        self.unit = match self.unit {
                            TempUnit::Celsius => TempUnit::Fahrenheit,
                            TempUnit::Fahrenheit => TempUnit::Celsius,
                        };
                    }

                    KeyCode::Char('s') => {
                        self.is_editing = true;
                    }

                    _ => {}
                }
            }
            _ => {}
        }
    }

    pub fn run(&mut self, terminal: &mut ratatui::DefaultTerminal) -> Result<()> {
        let events = event::EventHandler::new();

        while self.running {
            terminal.draw(|frame| {
                ui::render(frame, &self);
            })?;

            let event = events.next()?;
            self.update(event);
        }

        Ok(())
    }
}
