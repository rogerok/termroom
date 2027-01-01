mod crt;
mod teletype;

use ratatui::Frame;
use ratatui::layout::{Constraint, Flex, Layout, Rect};
use ratatui::style::{Color, Stylize};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use crate::app::App;
use crate::slide::{SLIDES, Slide};

const DESK: Color = Color::Rgb(24, 37, 39);

pub(crate) fn render(frame: &mut Frame, app: &App) {
    let [content, footer] =
        Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(frame.area());

    match SLIDES[app.current_slide()] {
        Slide::Title => render_title(frame, content),
        Slide::Teletype => teletype::render(frame, content, app.teletype()),
        Slide::Crt => crt::render(frame, content, app.crt()),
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

fn render_footer(frame: &mut Frame, area: Rect, app: &App) {
    let [left, right] = Layout::horizontal([Constraint::Fill(1), Constraint::Fill(1)])
        .flex(Flex::SpaceBetween)
        .areas(area);

    frame.render_widget(Line::from(vec!["q".bold(), " - выход".into()]), left);

    frame.render_widget(
        Paragraph::new(format!("слайд {}", app.current_slide() + 1)).right_aligned(),
        right,
    );
}
