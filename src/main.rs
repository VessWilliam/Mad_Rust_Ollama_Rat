mod action;
mod app;
mod constant;
mod jobs;
mod platform;
mod ui;

use anyhow::Result;
use ratatui::{
    DefaultTerminal,
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
};

use app::App;
use constant::TICK;

fn main() -> Result<()> {
    ratatui::run(run_app)
}

fn run_app(terminal: &mut DefaultTerminal) -> Result<()> {
    let mut app = App::default();

    loop {
        app.poll_job();
        terminal.draw(|frame| ui::draw_main(frame, &app))?;

        let key = match read_key()? {
            Some(key) => key,
            None => continue,
        };

        match app.handle_key(key) {
            true => return Ok(()),
            false => {}
        }
    }
}

fn read_key() -> Result<Option<KeyCode>> {
    match event::poll(TICK)? {
        false => Ok(None),
        true => match event::read()? {
            Event::Key(key) if key.kind == KeyEventKind::Press => Ok(Some(key.code)),
            _ => Ok(None),
        },
    }
}
