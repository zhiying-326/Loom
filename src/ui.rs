//! Rendering. Pure function of `&App` — no state lives here.

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint};
use ratatui::style::Stylize;
use ratatui::text::Line;
use ratatui::widgets::{Block, Paragraph};

use crate::app::App;

pub fn draw(frame: &mut Frame, _app: &App) {
    let area = frame.area();

    let card = area.centered(Constraint::Length(56), Constraint::Length(7));
    let text = vec![
        Line::from(""),
        Line::from("weave your system".bold()),
        Line::from(""),
        Line::from("a ratatui installer frontend".dim()),
        Line::from("M1 scaffold · NixOS wizard comes next".dim()),
    ];
    let block = Block::bordered()
        .title(" Loom ")
        .title_alignment(Alignment::Center);
    frame.render_widget(
        Paragraph::new(text)
            .alignment(Alignment::Center)
            .block(block),
        card,
    );

    let hint = Line::from(vec![" q ".bold(), "quit".dim()]);
    let hint_area = area.centered(Constraint::Length(56), Constraint::Length(1));
    // Place the hint right below the card.
    let hint_area = ratatui::layout::Rect {
        y: card.y + card.height + 1,
        ..hint_area
    };
    frame.render_widget(Paragraph::new(hint).alignment(Alignment::Center), hint_area);
}
