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
use tokio::time::{Interval, MissedTickBehavior, interval};

use crate::app::{App, Message};
use crate::event::handle_event;
use crate::terminal::TerminalGuard;

fn create_timer(period: Duration) -> Interval {
    let mut timer = interval(period);
    timer.set_missed_tick_behavior(MissedTickBehavior::Delay);
    timer
}

pub async fn run() -> io::Result<()> {
    let mut app = App::default();

    let _guard = TerminalGuard::init()?;

    let stdout = io::stdout();
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let mut events = EventStream::new();
    let mut timer: Option<Interval> = None;

    while !app.should_quit() {
        terminal.draw(|frame| view::render(frame, &app))?;

        let desired_period = app.animation_period();
        let current_period = timer.as_ref().map(Interval::period);

        if desired_period != current_period {
            timer = desired_period.map(create_timer);
        }

        let msg = tokio::select! {
            event = events.next() => {
                let Some(event) = event else {
                    break;
                };
                handle_event(event?)
            }

            _ = async {
                if let Some(t) = timer.as_mut() {
                    t.tick().await;
                }
            }, if timer.is_some() => {
                Some(Message::Tick)
            }
        };

        if let Some(m) = msg {
            app::update(&mut app, m);
        }
    }

    Ok(())
}
