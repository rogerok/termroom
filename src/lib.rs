use crossterm::event::KeyModifiers;
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::event::{Event, KeyCode, KeyEventKind::Press, read};
use ratatui::layout::{Constraint, Flex, Layout, Rect};
use ratatui::{Frame, Terminal};
use std::cmp::min;

use ratatui::style::Stylize;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;
use std::io;

enum Slide {
    Title,
    Teletype,
    Crt,
}

enum Message {
    NextSlide,
    PrevSlide,
    Quit,
}

fn update(app: &mut App, msg: Message) {
    match msg {
        Message::NextSlide => app.next_slide(),
        Message::PrevSlide => app.previous_slide(),
        Message::Quit => app.quit(),
    }
}

const SLIDES: &[Slide] = &[Slide::Title, Slide::Teletype, Slide::Crt];
const SLIDE_COUNT: usize = SLIDES.len();
fn render_title(frame: &mut Frame, area: Rect) {
    let [title, _, subtitle] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .flex(Flex::Center)
    .areas(area);

    frame.render_widget(Paragraph::new("TermRoom").centered().cyan().bold(), title);
    frame.render_widget(
        Paragraph::new("Как устроены терминалы и TUI")
            .centered()
            .cyan()
            .bold(),
        subtitle,
    );
}

fn render_teletype(frame: &mut Frame, area: Rect) {
    let [title] = Layout::vertical([Constraint::Length(1)])
        .flex(Flex::Center)
        .areas(area);

    frame.render_widget(Paragraph::new("Телетайп").centered().cyan().bold(), title);
}

fn render_crt(frame: &mut Frame, area: Rect) {
    let [title] = Layout::vertical([Constraint::Length(1)])
        .flex(Flex::Center)
        .areas(area);

    frame.render_widget(
        Paragraph::new("CRT-терминал").centered().cyan().bold(),
        title,
    );
}
fn render_footer(frame: &mut Frame, area: Rect, app: &App) {
    let [left, right] = Layout::horizontal([Constraint::Fill(1), Constraint::Fill(1)])
        .flex(Flex::SpaceBetween)
        .areas(area);

    frame.render_widget(
        Line::from(vec!["q - ".green().bold(), "выход".green().on_light_red()]),
        left,
    );
    frame.render_widget(
        Paragraph::new(format!("слайд {}", app.current_slide + 1)).right_aligned(),
        right,
    );
}

#[derive(Debug, Default)]
struct App {
    should_quit: bool,
    current_slide: usize,
}

impl App {
    fn next_slide(&mut self) {
        self.current_slide = min(self.current_slide + 1, SLIDE_COUNT - 1);
    }

    fn previous_slide(&mut self) {
        self.current_slide = self.current_slide.saturating_sub(1);
    }

    fn quit(&mut self) {
        self.should_quit = true;
    }
}

struct TerminalGuard {}

impl TerminalGuard {
    pub fn init() -> io::Result<Self> {
        let stdout = io::stdout();
        enable_raw_mode()?;
        let guard = Self {};
        execute!(&stdout, EnterAlternateScreen)?;

        Ok(guard)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let stdout = io::stdout();
        let _ = execute!(&stdout, LeaveAlternateScreen);
        let _ = disable_raw_mode();
    }
}

pub fn read_event() -> io::Result<Event> {
    read()
}

fn view(frame: &mut Frame, app: &App) {
    let [content, footer] =
        Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(frame.area());

    match SLIDES[app.current_slide] {
        Slide::Title => render_title(frame, content),
        Slide::Teletype => render_teletype(frame, content),
        Slide::Crt => render_crt(frame, content),
    }

    render_footer(frame, footer, app);
}

fn handle_event(event: Event) -> Option<Message> {
    let Event::Key(key) = event else {
        return None;
    };

    if key.kind != Press {
        return None;
    }

    match key.code {
        KeyCode::Char('q') if key.modifiers.is_empty() => Some(Message::Quit),
        KeyCode::Char('c') if key.modifiers == KeyModifiers::CONTROL => Some(Message::Quit),
        KeyCode::Right => Some(Message::NextSlide),
        KeyCode::Left => Some(Message::PrevSlide),
        _ => None,
    }
}

pub fn run() -> io::Result<()> {
    let mut app = App::default();

    let _guard = TerminalGuard::init()?;

    let stdout = io::stdout();
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    while !app.should_quit {
        terminal.draw(|frame| view(frame, &app))?;
        let event = read_event()?;

        if let Some(msg) = handle_event(event) {
            update(&mut app, msg);
        }
    }

    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;
    use crossterm::event::{KeyEvent, KeyEventKind};

    #[test]
    fn right_arrow_requests_next_slide() {
        let event = Event::Key(KeyEvent::new(KeyCode::Right, KeyModifiers::NONE));

        assert!(matches!(handle_event(event), Some(Message::NextSlide)));
    }

    #[test]
    fn left_arrow_requests_previous_slide() {
        let event = Event::Key(KeyEvent::new(KeyCode::Left, KeyModifiers::NONE));

        assert!(matches!(handle_event(event), Some(Message::PrevSlide)));
    }

    #[test]
    fn q_requests_quit() {
        let event = Event::Key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE));

        assert!(matches!(handle_event(event), Some(Message::Quit)));
    }

    #[test]
    fn ctrl_c_requests_quit() {
        let event = Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));

        assert!(matches!(handle_event(event), Some(Message::Quit)));
    }

    #[test]
    fn ctrl_q_is_ignored() {
        let event = Event::Key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL));

        assert!(handle_event(event).is_none());
    }

    #[test]
    fn plain_c_is_ignored() {
        let event = Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::NONE));

        assert!(handle_event(event).is_none());
    }

    #[test]
    fn unbound_key_is_ignored() {
        let event = Event::Key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE));

        assert!(handle_event(event).is_none());
    }

    #[test]
    fn arrow_repeat_and_release_are_ignored() {
        for kind in [KeyEventKind::Repeat, KeyEventKind::Release] {
            let key = KeyEvent::new_with_kind(KeyCode::Right, KeyModifiers::NONE, kind);

            assert!(handle_event(Event::Key(key)).is_none(), "{kind:?}");
        }
    }

    #[test]
    fn resize_produces_no_message() {
        assert!(handle_event(Event::Resize(80, 24)).is_none());
    }

    #[test]
    fn next_slide_increments_index() {
        let mut app = App::default();

        app.next_slide();

        assert_eq!(app.current_slide, 1);
    }

    #[test]
    fn next_slide_stays_on_last() {
        let mut app = App {
            current_slide: SLIDE_COUNT - 1,
            should_quit: false,
        };

        app.next_slide();

        assert_eq!(app.current_slide, SLIDE_COUNT - 1);
    }

    #[test]
    fn prev_slide_decrements_index() {
        let mut app = App {
            current_slide: 1,
            should_quit: false,
        };

        app.previous_slide();

        assert_eq!(app.current_slide, 0);
    }

    #[test]
    fn previous_slide_stays_on_first() {
        let mut app = App {
            current_slide: 0,
            should_quit: false,
        };

        app.previous_slide();

        assert_eq!(app.current_slide, 0);
    }
}
