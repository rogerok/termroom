use ratatui::Frame;
use ratatui::layout::Constraint::{Fill, Length};
use ratatui::layout::{Layout, Margin, Rect};
use ratatui::style::{Color, Stylize};
use ratatui::text::Line;
use ratatui::widgets::{Block, Paragraph, Wrap};

use super::DESK;
use crate::app::CrtState;

const GLASS: Color = Color::Rgb(24, 16, 8);
const AMBER: Color = Color::Rgb(255, 174, 48);
const BRIGHT: Color = Color::Rgb(255, 211, 112);
const TITLE: [&str; 4] = [
    "▄▀▀▄ █▀▀▄ ▀▀█▀▀     ▀▀█▀▀ █▀▀▀ █▀▀▄ █   █ █   █ █  █ ▄▀▀▄  ▄▀▀█",
    "█    █  █   █   ▄▄▄   █   █▄▄  █  █ ██ ██ █ ▄██ █▄▄█ █  █  █  █",
    "█    █▀█    █         █   █    █▀▀  █ ▀ █ ██▀ █ █  █ █▀▀█  █  █",
    "▀▄▄▀ █ ▀▄   █         █   █▄▄▄ █    █   █ █   █ █  █ █  █ ▄▀  █",
];

pub(super) fn render(frame: &mut Frame, area: Rect, crt: &CrtState) {
    let screen = if area.width >= 48 && area.height >= 15 {
        render_monitor(frame, area)
    } else {
        area
    };
    frame.render_widget(Block::new().bg(GLASS), screen);

    let large = screen.width >= 65 && screen.height >= 11;
    let title_height = if large { 4 } else { 1 };
    let content = if screen.width < 32 {
        screen
    } else {
        screen.centered(Length(63), Length(title_height + 5))
    };
    let [title, body, prompt] = Layout::vertical([Length(title_height), Fill(1), Length(1)])
        .spacing(1)
        .areas(content);
    if large {
        for (row, pixels) in title.rows().zip(TITLE) {
            frame.render_widget(pixels.fg(AMBER), row);
        }
    } else {
        frame.render_widget(
            Line::from("CRT-терминал").centered().fg(AMBER).bold(),
            title,
        );
    }

    let column = body.centered(Length(32), Length(body.height));
    let message = "Теперь текст живёт на экране.\nЕго можно изменять.";
    if column.width < 32 {
        let wrapped = Paragraph::new(message)
            .fg(AMBER)
            .bold()
            .wrap(Wrap { trim: true });
        frame.render_widget(wrapped, column);
    } else {
        for (row, line) in column.rows().zip(message.lines()) {
            frame.render_widget(line.fg(AMBER).bold(), row);
        }
    }

    // Сохраняем стиль пробела после «>», чтобы при мигании менялась одна ячейка.
    let command = if crt.cursor_visible() { "> █" } else { ">  " };
    frame.render_widget(
        command.fg(BRIGHT).bold(),
        prompt.centered(Length(32), Length(1)),
    );
}

fn render_monitor(frame: &mut Frame, area: Rect) -> Rect {
    let plastic = Color::Rgb(207, 194, 164);
    let trim = Color::Rgb(69, 62, 50);
    frame.render_widget(Block::new().bg(DESK), area);
    let case = area.centered(Length(77), Length(25));
    frame.render_widget(Block::new().bg(plastic), case);
    let [bezel, _, controls] =
        Layout::vertical([Fill(1), Length(1), Length(1)]).areas(case.inner(Margin::new(3, 1)));
    frame.render_widget(Block::new().bg(trim), bezel);

    let [plate, vents, lamp] = Layout::horizontal([Length(13), Fill(1), Length(5)]).areas(controls);
    frame.render_widget("  TERMROOM   ".fg(plastic).bg(trim).bold(), plate);
    frame.render_widget(Line::from("//////////////////").centered().fg(trim), vents);
    frame.render_widget("  ●  ".fg(AMBER).bg(trim), lamp);
    bezel.inner(Margin::new(1, 1))
}
