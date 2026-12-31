mod app;
mod event;
mod slide;
mod terminal;
mod view;
use std::io;
use std::time::Duration;

use crossterm::event::EventStream;
use futures_util::StreamExt;
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use tokio::time::{MissedTickBehavior, interval};

use crate::app::{App, Message};
use crate::event::handle_event;
use crate::terminal::TerminalGuard;

pub async fn run() -> io::Result<()> {
    let mut app = App::default();

    let _guard = TerminalGuard::init()?;

    let stdout = io::stdout();

    let backend = CrosstermBackend::new(stdout);

    let mut terminal = Terminal::new(backend)?;
    let mut events = EventStream::new();
    let mut timer = interval(Duration::from_millis(100));
    timer.set_missed_tick_behavior(MissedTickBehavior::Delay);

    while !app.should_quit() {
        terminal.draw(|frame| view::render(frame, &app))?;

        let msg = tokio::select! {
            event = events.next() => {
                let Some(event) = event else {
                    break;
                };
                handle_event(event?)
            }

            _ = timer.tick(), if app.animation_active() => {
                Some(Message::Tick)
            }
        };

        if let Some(m) = msg {
            app::update(&mut app, m);
        }
    }

    Ok(())
}
