use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::app::App;

pub fn draw(f: &mut Frame, app: &App, area: Rect) {
    let c = &app.state.cpu;

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(0),
        ])
        .split(area);

    // Governor
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(32), Constraint::Min(0)])
        .split(rows[0]);

    let color = match c.governor.as_str() {
        "performance" => Color::Red,
        "schedutil" => Color::Green,
        "powersave" => Color::Blue,
        _ => Color::Yellow,
    };

    let p = Paragraph::new(Line::from(Span::styled(
        &c.governor,
        Style::default().fg(color).add_modifier(Modifier::BOLD),
    )))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title(" CPU Governor "),
    );
    f.render_widget(p, chunks[0]);

    let available = c.available_governors.join("  ");
    let hint = Paragraph::new(Line::from(Span::styled(
        format!(" schedutil recommended. Available: {available}"),
        Style::default().fg(Color::DarkGray),
    )));
    f.render_widget(hint, chunks[1]);

    // Autogroup
    let chunks2 = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(32), Constraint::Min(0)])
        .split(rows[1]);

    let (label, color) = if c.autogroup {
        ("enabled", Color::Green)
    } else {
        ("disabled", Color::Yellow)
    };

    let p2 = Paragraph::new(Line::from(Span::styled(
        label,
        Style::default().fg(color).add_modifier(Modifier::BOLD),
    )))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title(" sched_autogroup "),
    );
    f.render_widget(p2, chunks2[0]);

    let hint2 = Paragraph::new(Line::from(Span::styled(
        " Groups processes by terminal session. Keeps desktop responsive while compiling",
        Style::default().fg(Color::DarkGray),
    )));
    f.render_widget(hint2, chunks2[1]);
}
