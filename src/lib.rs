mod app;
mod event;
mod slide;
mod terminal;
mod view;

use std::io;

use crossterm::event::EventStream;
use futures_util::StreamExt;
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;

use crate::app::App;
use crate::event::handle_event;
use crate::terminal::TerminalGuard;

pub async fn run() -> io::Result<()> {
    let mut app = App::default();

    let _guard = TerminalGuard::init()?;

    let stdout = io::stdout();

    let backend = CrosstermBackend::new(stdout);

    let mut terminal = Terminal::new(backend)?;
    let mut events = EventStream::new();

    while !app.should_quit() {
        terminal.draw(|frame| view::render(frame, &app))?;

        let Some(event) = events.next().await else {
            break;
        };

        if let Some(m) = handle_event(event?) {
            app::update(&mut app, m)
        }
    }

    Ok(())
}
