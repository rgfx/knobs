use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table},
    Frame,
};

use crate::app::App;

pub fn draw(f: &mut Frame, app: &App, area: Rect) {
    let io = &app.state.io;

    if io.devices.is_empty() {
        let p = Paragraph::new("No block devices found").block(
            Block::default()
                .borders(Borders::ALL)
                .title(" IO Scheduler "),
        );
        f.render_widget(p, area);
        return;
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(3)])
        .split(area);

    let header = Row::new(vec![
        Cell::from("Device").style(Style::default().add_modifier(Modifier::BOLD)),
        Cell::from("Scheduler").style(Style::default().add_modifier(Modifier::BOLD)),
        Cell::from("Read Ahead (kb)").style(Style::default().add_modifier(Modifier::BOLD)),
        Cell::from("Available").style(Style::default().add_modifier(Modifier::BOLD)),
    ])
    .style(Style::default().fg(Color::Yellow));

    let rows: Vec<Row> = io
        .devices
        .iter()
        .map(|dev| {
            let sched_color = match dev.scheduler.as_str() {
                "none" => Color::Green,
                "bfq" => Color::Cyan,
                "mq-deadline" => Color::Yellow,
                _ => Color::White,
            };
            Row::new(vec![
                Cell::from(dev.name.clone()),
                Cell::from(dev.scheduler.clone()).style(
                    Style::default()
                        .fg(sched_color)
                        .add_modifier(Modifier::BOLD),
                ),
                Cell::from(dev.read_ahead_kb.to_string()),
                Cell::from(dev.available_schedulers.join("  "))
                    .style(Style::default().fg(Color::DarkGray)),
            ])
        })
        .collect();

    let table = Table::new(
        rows,
        [
            Constraint::Length(12),
            Constraint::Length(14),
            Constraint::Length(16),
            Constraint::Min(0),
        ],
    )
    .header(header)
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title(" IO Scheduler & Read Ahead "),
    );

    f.render_widget(table, chunks[0]);

    let hint = Paragraph::new(Line::from(vec![
        Span::styled(" none", Style::default().fg(Color::Green)),
        Span::raw(" = NVMe (let drive decide)  "),
        Span::styled("bfq", Style::default().fg(Color::Cyan)),
        Span::raw(" = SSD/HDD desktop (prioritizes interactive tasks)  "),
        Span::styled("mq-deadline", Style::default().fg(Color::Yellow)),
        Span::raw(" = general purpose"),
    ]))
    .block(Block::default().borders(Borders::ALL));
    f.render_widget(hint, chunks[1]);
}
