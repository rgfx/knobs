use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::app::App;

pub fn draw(f: &mut Frame, app: &App, area: Rect) {
    let t = &app.state.telemetry;

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5), // CPU pressure
            Constraint::Length(5), // Memory pressure
            Constraint::Length(5), // IO pressure
            Constraint::Length(5), // vmstat
            Constraint::Min(0),
        ])
        .split(area);

    draw_psi(
        f,
        chunks[0],
        "CPU Pressure",
        t.cpu_pressure.some_avg10,
        t.cpu_pressure.some_avg60,
        t.cpu_pressure.full_avg10,
        t.cpu_pressure.full_avg60,
    );

    draw_psi(
        f,
        chunks[1],
        "Memory Pressure",
        t.memory_pressure.some_avg10,
        t.memory_pressure.some_avg60,
        t.memory_pressure.full_avg10,
        t.memory_pressure.full_avg60,
    );

    draw_psi(
        f,
        chunks[2],
        "IO Pressure",
        t.io_pressure.some_avg10,
        t.io_pressure.some_avg60,
        t.io_pressure.full_avg10,
        t.io_pressure.full_avg60,
    );

    draw_vmstat(f, chunks[3], t.swap_in, t.swap_out, t.pgmajfault);
}

fn draw_psi(
    f: &mut Frame,
    area: Rect,
    title: &str,
    some_10: f32,
    some_60: f32,
    full_10: f32,
    full_60: f32,
) {
    let inner = Block::default()
        .borders(Borders::ALL)
        .title(format!(" {title} (PSI) "));
    let inner_area = inner.inner(area);
    f.render_widget(inner, area);

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Length(1)])
        .split(inner_area);

    let some_color = pressure_color(some_10);
    let full_color = pressure_color(full_10);

    let some_healthy = some_10 == 0.0 && some_60 == 0.0;
    let full_healthy = full_10 == 0.0 && full_60 == 0.0;

    let some_line = Line::from(vec![
        Span::styled("some ", Style::default().fg(Color::DarkGray)),
        Span::styled(
            format!("avg10={some_10:.2}%  avg60={some_60:.2}%"),
            Style::default().fg(some_color).add_modifier(Modifier::BOLD),
        ),
        if some_healthy {
            Span::styled("  ✓ healthy", Style::default().fg(Color::Green))
        } else {
            Span::styled("  % of time ≥1 task stalled", Style::default().fg(Color::DarkGray))
        },
    ]);

    let full_line = Line::from(vec![
        Span::styled("full ", Style::default().fg(Color::DarkGray)),
        Span::styled(
            format!("avg10={full_10:.2}%  avg60={full_60:.2}%"),
            Style::default().fg(full_color).add_modifier(Modifier::BOLD),
        ),
        if full_healthy {
            Span::styled("  ✓ healthy", Style::default().fg(Color::Green))
        } else {
            Span::styled("  % of time ALL tasks stalled", Style::default().fg(Color::DarkGray))
        },
    ]);

    f.render_widget(Paragraph::new(some_line), rows[0]);
    f.render_widget(Paragraph::new(full_line), rows[1]);
}

fn draw_vmstat(f: &mut Frame, area: Rect, swap_in: u64, swap_out: u64, pgmajfault: u64) {
    let block = Block::default().borders(Borders::ALL).title(" vmstat ");
    let inner = block.inner(area);
    f.render_widget(block, area);

    let swap_color = if swap_in > 0 || swap_out > 0 {
        Color::Red
    } else {
        Color::Green
    };
    let fault_color = if pgmajfault > 100 {
        Color::Yellow
    } else {
        Color::Green
    };

    let line = Line::from(vec![
        Span::raw("swap_in: "),
        Span::styled(
            swap_in.to_string(),
            Style::default().fg(swap_color).add_modifier(Modifier::BOLD),
        ),
        Span::raw("   swap_out: "),
        Span::styled(
            swap_out.to_string(),
            Style::default().fg(swap_color).add_modifier(Modifier::BOLD),
        ),
        Span::raw("   pgmajfault: "),
        Span::styled(
            pgmajfault.to_string(),
            Style::default()
                .fg(fault_color)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            "   (non-zero swap = active swapping, investigate swappiness)",
            Style::default().fg(Color::DarkGray),
        ),
    ]);

    f.render_widget(Paragraph::new(line), inner);
}

fn pressure_color(avg10: f32) -> Color {
    match avg10 {
        v if v < 5.0 => Color::Green,
        v if v < 20.0 => Color::Yellow,
        _ => Color::Red,
    }
}
