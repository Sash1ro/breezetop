use ratatui::{
    layout::Alignment,
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, BorderType, Borders, Paragraph},
};

use crate::app::App;

pub fn city_input(app: &App) -> Paragraph<'_> {
    let border_color = if app.is_editing {
        Color::Cyan
    } else {
        Color::DarkGray
    };

    let block = Block::default()
        .title(" City ")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(border_color));

    Paragraph::new(app.city_input.as_str())
        .block(block)
        .style(Style::default().fg(Color::White))
}

pub fn weather_body(_app: &App) -> Paragraph<'static> {
    Paragraph::new("Weather information coming soon...")
        .centered()
        .style(Style::default().fg(Color::DarkGray))
}

fn block_footer(app: &App) -> Line<'_> {
    let footer_string: String;

    if app.is_editing {
        footer_string = " <esc> quit | <enter> confirm ".to_string()
    } else {
        footer_string = " <q> quit | <s> change city | <u> switch unit ".to_string()
    }

    Line::from(footer_string.to_owned())
        .style(
            Style::default()
                .fg(Color::DarkGray)
                .remove_modifier(Modifier::BOLD),
        )
        .alignment(Alignment::Center)
}

pub fn main_block(app: &App) -> Block<'_> {
    Block::default()
        .title(format!(" {} - {} ", app.name, app.version))
        .title_alignment(Alignment::Center)
        .title_style(Style::default().fg(Color::Cyan).bold())
        .title_bottom(block_footer(app))
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::Gray))
        .borders(Borders::ALL)
}
