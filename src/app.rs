use std::cmp::min;
use std::time::Duration;

use crate::slide::{SLIDE_COUNT, SLIDES, Slide};

#[derive(Debug, Default)]
pub(crate) struct App {
    should_quit: bool,
    current_slide: usize,
    teletype: TeletypeState,
    crt: CrtState,
}

impl App {
    pub(crate) fn current_slide(&self) -> usize {
        self.current_slide
    }

    pub(crate) fn should_quit(&self) -> bool {
        self.should_quit
    }

    fn next_slide(&mut self) {
        self.current_slide = min(self.current_slide + 1, SLIDE_COUNT - 1);
    }

    fn previous_slide(&mut self) {
        self.current_slide = self.current_slide.saturating_sub(1);
    }

    fn quit(&mut self) {
        self.should_quit = true;
    }

    fn tick(&mut self) {
        match SLIDES[self.current_slide()] {
            Slide::Title => {}
            Slide::Teletype => self.teletype.tick(),
            Slide::Crt => self.crt.tick(),
        }
    }

    pub(crate) fn animation_period(&self) -> Option<Duration> {
        let millis = match SLIDES[self.current_slide()] {
            Slide::Teletype if !self.teletype.is_finished() => 100,
            Slide::Crt => 500,
            Slide::Title | Slide::Teletype => return None,
        };
        Some(Duration::from_millis(millis))
    }

    /* Teletype */
    pub(crate) fn teletype(&self) -> &TeletypeState {
        &self.teletype
    }

    fn is_teletype_slide(&self) -> bool {
        matches!(SLIDES[self.current_slide()], Slide::Teletype)
    }

    fn with_visible_teletype(&mut self, action: fn(&mut TeletypeState)) {
        if self.is_teletype_slide() {
            action(&mut self.teletype);
        }
    }

    /* Crt */
    pub(crate) fn crt(&self) -> &CrtState {
        &self.crt
    }
}

#[derive(Debug)]
pub(crate) struct TeletypeState {
    visible_bytes: usize,
    text: &'static str,
}

impl Default for TeletypeState {
    fn default() -> Self {
        TeletypeState {
            visible_bytes: 0,
            text: "Телетайп\n\nНет экрана. Только бумага.\nКаждый символ остаётся навсегда.",
        }
    }
}

impl TeletypeState {
    fn tick(&mut self) {
        let remaining = &self.text[self.visible_bytes..];

        if let Some(ch) = remaining.chars().next() {
            self.visible_bytes += ch.len_utf8();
        }
    }

    pub fn is_finished(&self) -> bool {
        self.visible_bytes == self.text.len()
    }

    pub fn visible_text(&self) -> &str {
        &self.text[..self.visible_bytes]
    }

    fn reset(&mut self) {
        self.visible_bytes = 0;
    }
}

#[derive(Debug)]
pub(crate) struct CrtState {
    cursor_visible: bool,
}

impl Default for CrtState {
    fn default() -> Self {
        CrtState {
            cursor_visible: true,
        }
    }
}

impl CrtState {
    pub fn cursor_visible(&self) -> bool {
        self.cursor_visible
    }

    fn tick(&mut self) {
        self.cursor_visible = !self.cursor_visible;
    }
}

pub(crate) enum Message {
    NextSlide,
    PrevSlide,
    Tick,
    Quit,
    RestartAnimation,
}

pub(crate) fn update(app: &mut App, msg: Message) {
    match msg {
        Message::NextSlide => app.next_slide(),
        Message::PrevSlide => app.previous_slide(),
        Message::Quit => app.quit(),
        Message::RestartAnimation => app.with_visible_teletype(TeletypeState::reset),
        Message::Tick => app.tick(),
    }
}

#[cfg(test)]
mod test {
    use super::{App, SLIDE_COUNT};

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
            ..Default::default()
        };

        app.next_slide();

        assert_eq!(app.current_slide, SLIDE_COUNT - 1);
    }

    #[test]
    fn prev_slide_decrements_index() {
        let mut app = App {
            current_slide: 1,
            ..Default::default()
        };

        app.previous_slide();

        assert_eq!(app.current_slide, 0);
    }

    #[test]
    fn previous_slide_stays_on_first() {
        let mut app = App::default();

        app.previous_slide();

        assert_eq!(app.current_slide, 0);
    }
}
