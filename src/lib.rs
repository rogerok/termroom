mod app;
mod event;
mod slide;
mod terminal;
mod view;

use std::io;

use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;

use crate::app::App;
use crate::event::{handle_event, read_event};
use crate::terminal::TerminalGuard;

pub fn run() -> io::Result<()> {
    let mut app = App::default();

    let _guard = TerminalGuard::init()?;

    let stdout = io::stdout();

    let backend = CrosstermBackend::new(stdout);

    let mut terminal = Terminal::new(backend)?;

    while !app.should_quit() {
        terminal.draw(|frame| view::render(frame, &app))?;

        let event = read_event()?;

        if let Some(msg) = handle_event(event) {
            app::update(&mut app, msg);
        }
    }

    Ok(())
}
