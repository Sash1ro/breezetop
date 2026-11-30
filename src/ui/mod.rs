mod layout;
mod widgets;

use ratatui::Frame;

use crate::app::App;
use layout::{centered_card, split_inner};
use widgets::{city_input, main_block, weather_body};

pub fn render(frame: &mut Frame, app: &App) {
    let main_area = centered_card(frame.area(), 90, 30);
    let main_block = main_block(app);

    let inner_area = main_block.inner(main_area);
    let (input_area, body_area) = split_inner(inner_area);

    frame.render_widget(main_block, main_area);
    frame.render_widget(city_input(app), input_area);
    frame.render_widget(weather_body(app), body_area);
}
