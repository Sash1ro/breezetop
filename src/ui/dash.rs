use ratatui::{
    Frame,
    widgets::{Block, Borders, Paragraph},
};

use crate::app::App;

pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();

    let block = Block::default()
        .title(format!(" Weather - {} ", app.current_city))
        .borders(Borders::ALL);

    let paragraph = Paragraph::new("Welcome to Weather TUI")
        .block(block);

    frame.render_widget(paragraph, area);
}