use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, Paragraph},
    Frame,
};

use crate::app::App;
use crate::kernel::memory::ThpMode;

pub fn draw(f: &mut Frame, app: &App, area: Rect) {
    let m = &app.state.memory;

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(0),
        ])
        .split(area);

    draw_gauge(f, rows[0], "vm.swappiness", m.swappiness, 0, 200,
        "How willing the kernel is to swap memory to disk. Lower = keep more in RAM. Desktop: 10, Server: 60. Max 200 on kernel 5.8+");

    draw_gauge(f, rows[1], "vm.vfs_cache_pressure", m.vfs_cache_pressure, 0, 500,
        "How aggressively to reclaim filesystem metadata cache. Lower = keep more cached. Desktop with RAM: 50");

    draw_gauge(f, rows[2], "vm.dirty_ratio", m.dirty_ratio, 0, 100,
        "Max % of RAM that can hold dirty (unwritten) data before writes block. Lower = more frequent flushes");

    draw_gauge(
        f,
        rows[3],
        "vm.dirty_background_ratio",
        m.dirty_background_ratio,
        0,
        100,
        "% of RAM dirty data before background flush starts. Should be lower than dirty_ratio",
    );

    draw_value(f, rows[4], "vm.max_map_count", &m.max_map_count.to_string(),
        "Max memory map regions per process. Increase if games or JVM apps crash. Default: 65530, Gaming: 1048576");

    draw_thp(f, rows[5], m.thp);
    draw_toggle(f, rows[6], "zswap", m.zswap_enabled,
        &format!("Compressed RAM cache for swap. Compressor: {}. Faster than hitting disk under memory pressure", m.zswap_compressor));
    draw_toggle(f, rows[7], "ksm", m.ksm,
        "Kernel Same Page Merging — deduplicates identical memory pages. Useful if running VMs/containers");
}

fn draw_gauge(f: &mut Frame, area: Rect, name: &str, value: u32, min: u32, max: u32, help: &str) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(32), Constraint::Min(0)])
        .split(area);

    let ratio = (value - min) as f64 / (max - min) as f64;
    let ratio = ratio.clamp(0.0, 1.0);

    let color = match ratio {
        r if r < 0.3 => Color::Green,
        r if r < 0.7 => Color::Yellow,
        _ => Color::Red,
    };

    let gauge = Gauge::default()
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(format!(" {name} ")),
        )
        .gauge_style(Style::default().fg(color))
        .ratio(ratio)
        .label(format!("{value}"));

    f.render_widget(gauge, chunks[0]);

    let hint = Paragraph::new(Line::from(Span::styled(
        format!(" {help}"),
        Style::default().fg(Color::DarkGray),
    )));
    f.render_widget(hint, chunks[1]);
}

fn draw_value(f: &mut Frame, area: Rect, name: &str, value: &str, help: &str) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(32), Constraint::Min(0)])
        .split(area);

    let p = Paragraph::new(Line::from(vec![Span::styled(
        value,
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    )]))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title(format!(" {name} ")),
    );
    f.render_widget(p, chunks[0]);

    let hint = Paragraph::new(Line::from(Span::styled(
        format!(" {help}"),
        Style::default().fg(Color::DarkGray),
    )));
    f.render_widget(hint, chunks[1]);
}

fn draw_toggle(f: &mut Frame, area: Rect, name: &str, enabled: bool, help: &str) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(32), Constraint::Min(0)])
        .split(area);

    let (label, color) = if enabled {
        ("enabled", Color::Green)
    } else {
        ("disabled", Color::DarkGray)
    };

    let p = Paragraph::new(Line::from(Span::styled(
        label,
        Style::default().fg(color).add_modifier(Modifier::BOLD),
    )))
    .block(Block::default().borders(Borders::ALL).title(format!(" {name} ")));
    f.render_widget(p, chunks[0]);

    let hint = Paragraph::new(Line::from(Span::styled(
        format!(" {help}"),
        Style::default().fg(Color::DarkGray),
    )));
    f.render_widget(hint, chunks[1]);
}

fn draw_thp(f: &mut Frame, area: Rect, mode: ThpMode) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(32), Constraint::Min(0)])
        .split(area);

    let (label, color) = match mode {
        ThpMode::Always => ("always", Color::Red),
        ThpMode::Madvise => ("madvise", Color::Green),
        ThpMode::Never => ("never", Color::Yellow),
    };

    let p = Paragraph::new(Line::from(Span::styled(
        label,
        Style::default().fg(color).add_modifier(Modifier::BOLD),
    )))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title(" transparent_hugepage "),
    );
    f.render_widget(p, chunks[0]);

    let hint = Paragraph::new(Line::from(Span::styled(
        " madvise recommended for desktop. always causes micro-stutters in games/audio",
        Style::default().fg(Color::DarkGray),
    )));
    f.render_widget(hint, chunks[1]);
}
