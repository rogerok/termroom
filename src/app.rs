use std::cmp::min;

use crate::slide::SLIDE_COUNT;

#[derive(Debug, Default)]
pub(crate) struct App {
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

    pub(crate) fn current_slide(&self) -> usize {
        self.current_slide
    }

    pub(crate) fn should_quit(&self) -> bool {
        self.should_quit
    }
}

pub(crate) enum Message {
    NextSlide,
    PrevSlide,
    Quit,
}

pub(crate) fn update(app: &mut App, msg: Message) {
    match msg {
        Message::NextSlide => app.next_slide(),
        Message::PrevSlide => app.previous_slide(),
        Message::Quit => app.quit(),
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
