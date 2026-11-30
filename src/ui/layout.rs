use ratatui::layout::{Constraint, Layout, Rect};

pub fn centered_card(area: Rect, width: u16, height: u16) -> Rect {
    let vertical = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(height),
        Constraint::Fill(1),
    ])
    .split(area);

    let horizontal = Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Length(width),
        Constraint::Fill(1),
    ])
    .split(vertical[1]);

    horizontal[1]
}

pub fn split_inner(inner_area: Rect) -> (Rect, Rect) {
    let constraints = [Constraint::Length(3), Constraint::Fill(1)];
    let layout = Layout::vertical(constraints);
    let [input_area, body] = inner_area.layout(&layout);
    (input_area, body)
}
