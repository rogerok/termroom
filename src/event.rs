use crossterm::event::KeyEventKind::Press;
use crossterm::event::{Event, KeyCode, KeyModifiers};

use crate::app::Message;

pub(crate) fn handle_event(event: Event) -> Option<Message> {
    let Event::Key(key) = event else {
        return None;
    };

    if key.kind != Press {
        return None;
    }

    let msg = match key.code {
        KeyCode::Char('q') if key.modifiers.is_empty() => Message::Quit,
        KeyCode::Char('c') if key.modifiers == KeyModifiers::CONTROL => Message::Quit,
        KeyCode::Char('r') if key.modifiers == KeyModifiers::CONTROL => Message::RestartAnimation,
        KeyCode::Right => Message::NextSlide,
        KeyCode::Left => Message::PrevSlide,
        _ => return None,
    };

    Some(msg)
}

#[cfg(test)]
mod test {
    use crossterm::event::{KeyEvent, KeyEventKind};

    use super::*;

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
}
