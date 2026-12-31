use ratatui::Frame;
use ratatui::layout::Constraint::Length;
use ratatui::layout::{Layout, Margin, Rect};
use ratatui::style::{Color, Stylize};
use ratatui::text::Line;
use ratatui::widgets::{Block, Paragraph, Wrap};

use crate::app::TeletypeState;

const DESK: Color = Color::Rgb(24, 37, 39);
const PAPER: Color = Color::Rgb(255, 242, 207);
const INK: Color = Color::Rgb(32, 29, 24);
const STAMP: Color = Color::Rgb(155, 48, 28);

pub(super) fn render(frame: &mut Frame, area: Rect, teletype: &TeletypeState) {
    if area.is_empty() {
        return;
    }
    frame.render_widget(Block::new().bg(DESK), area);
    let device = area.centered(Length(77), Length(25));
    let sheet = if device.width >= 69 && device.height >= 17 {
        let [sheet, machine] =
            Layout::vertical([Length(device.height - 7), Length(7)]).areas(device);
        render_machine(frame, machine);
        sheet.centered(Length(69), Length(sheet.height))
    } else {
        device
    };

    let content = render_paper(frame, sheet);
    render_text(frame, content, teletype.visible_text());
}

fn render_text(frame: &mut Frame, area: Rect, text: &str) {
    const COLUMN_WIDTH: u16 = 32;
    if area.width < COLUMN_WIDTH || area.height < 4 {
        let compact = Paragraph::new(text)
            .fg(INK)
            .bold()
            .wrap(Wrap { trim: true });
        frame.render_widget(compact, area);
        return;
    }

    let (heading, body) = text.split_once('\n').unwrap_or((text, ""));
    // Резервируем место под весь текст до первого тика, чтобы строки не сдвигались.
    let large = area.width >= 55 && area.height >= 8;
    let height = if large { 5 } else { 1 };
    let message = area.centered(Length(55), Length(height + 3));
    let [title, lines] = Layout::vertical([Length(height), Length(3)]).areas(message);

    if large {
        let buf = frame.buffer_mut();
        for (ch, column) in heading.chars().zip(title.columns().step_by(7)) {
            for (row, pixels) in title.rows().zip(letter(ch)) {
                buf.set_string(column.x, row.y, pixels, INK);
            }
        }
    } else {
        frame.render_widget(heading.fg(INK).bold(), title.centered(Length(8), Length(1)));
    }

    let column = lines.centered(Length(COLUMN_WIDTH), Length(lines.height));
    for (line, row) in body.lines().zip(column.rows()) {
        frame.render_widget(line.fg(INK).bold(), row);
    }
}

fn render_paper(frame: &mut Frame, sheet: Rect) -> Rect {
    frame.render_widget(Block::new().bg(PAPER), sheet);
    if sheet.width < 18 || sheet.height < 3 {
        return sheet;
    }

    let buf = frame.buffer_mut();
    for y in sheet.top()..sheet.bottom() {
        for x in [sheet.left() + 3, sheet.right() - 4] {
            buf[(x, y)].set_char('┊').set_fg(Color::Rgb(200, 178, 140));
        }
        if (y - sheet.top()).is_multiple_of(2) {
            for x in [sheet.left() + 1, sheet.right() - 2] {
                buf[(x, y)].set_char('●').set_fg(DESK);
            }
        }
    }

    let content = sheet.inner(Margin::new(5, 0));
    if sheet.width < 61 || sheet.height < 12 {
        return content;
    }

    let [_, header, text] =
        Layout::vertical([Length(2), Length(1), Length(sheet.height - 3)]).areas(content);
    let stamp = "────────────────  Т Е Л Е Г Р А М М А  ────────────────";
    frame.render_widget(Line::from(stamp.fg(STAMP).bold()).centered(), header);
    text
}

fn letter(ch: char) -> [&'static str; 5] {
    match ch {
        'Т' | 'т' => ["", "██████", "  ██", "  ██", "  ██"],
        'е' => ["", "██████", "██▄▄▄", "██▀▀▀", "██████"],
        'л' => ["", " ▄████", " ██ ██", " ██ ██", "██  ██"],
        'а' => ["", "▄████▄", "██  ██", "██████", "██  ██"],
        'й' => [" ▀▀▀▀", "██  ██", "██▄███", "███▀██", "██  ██"],
        'п' => ["", "██████", "██  ██", "██  ██", "██  ██"],
        _ => ["", "▄████▄", "   ▄█▀", "  ▀▀", "  ██"],
    }
}

fn render_machine(frame: &mut Frame, area: Rect) {
    let [roller, body] = Layout::vertical([Length(1), Length(6)]).areas(area);
    frame.render_widget(Block::new().bg(Color::Rgb(12, 19, 20)), roller);
    let steel = Color::Rgb(167, 162, 141);
    frame.render_widget("▐▓▓▌".fg(steel), roller);
    frame.render_widget(Line::from("▐▓▓▌").right_aligned().fg(steel), roller);
    frame.render_widget(Line::from("▀▄  ▄▀".fg(PAPER)).centered(), roller);

    let body = body.centered(Length(73), Length(6));
    let [badge, keys, _] = Layout::vertical([Length(2), Length(3), Length(1)]).areas(body);
    frame.render_widget(Block::new().bg(Color::Rgb(46, 99, 96)), body);
    let vents = "//////////                                       //////////";
    frame.render_widget(Line::from(vents).centered().fg(DESK), badge);
    let brand = "T E R M R O O M".fg(PAPER).bold();
    frame.render_widget(Line::from(brand).centered(), badge);

    let keys = keys.centered(Length(55), Length(3));
    let keyboard = Paragraph::new(
        "▀▀  ▀▀  ▀▀  ▀▀  ▀▀  ▀▀  ▀▀  ▀▀  ▀▀  ▀▀  ▀▀  ▀▀  ▀▀\n\
         ▀▀  ▀▀  ▀▀  ▀▀  ▀▀  ▀▀  ▀▀  ▀▀  ▀▀  ▀▀  ▀▀  ▀▀\n\
         ▀▀▀▀  ▀▀  ▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀  ▀▀  ▀▀▀▀",
    );
    frame.render_widget(keyboard.centered().fg(PAPER).bg(DESK), keys);
}
