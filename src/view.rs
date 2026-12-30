use ratatui::Frame;
use ratatui::layout::{Constraint, Flex, Layout, Rect};
use ratatui::style::Stylize;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use crate::app::{App, TeletypeState};
use crate::slide::{SLIDES, Slide};

pub(crate) fn render(frame: &mut Frame, app: &App) {
    let [content, footer] =
        Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(frame.area());

    match SLIDES[app.current_slide()] {
        Slide::Title => render_title(frame, content),
        Slide::Teletype => render_teletype(frame, content, app.teletype()),
        Slide::Crt => render_crt(frame, content),
    }

    render_footer(frame, footer, app);
}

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

fn render_teletype(frame: &mut Frame, area: Rect, teletype: &TeletypeState) {
    let [title] = Layout::vertical([Constraint::Length(1)])
        .flex(Flex::Center)
        .areas(area);

    frame.render_widget(
        Paragraph::new(teletype.visible_text())
            .centered()
            .cyan()
            .bold(),
        title,
    );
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
        Paragraph::new(format!("слайд {}", app.current_slide() + 1)).right_aligned(),
        right,
    );
}
