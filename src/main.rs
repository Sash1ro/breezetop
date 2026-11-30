mod app;
mod event;
mod term;
mod ui;

use anyhow::Result;

fn main() -> Result<()> {
    let mut terminal = term::init();
    let mut app = app::App::new();
    let result = app.run(&mut terminal);

    term::restore();
    result
}


