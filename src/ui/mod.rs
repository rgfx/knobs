mod cpu;
mod io;
mod memory;
mod telemetry;

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Tabs},
    Frame,
};

use crate::app::{App, Tab};

const TAB_PADDING_LEFT: &str = " ";
const TAB_PADDING_RIGHT: &str = " ";
const TAB_DIVIDER: &str = "|";

pub fn draw(f: &mut Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // tabs
            Constraint::Min(0),    // content
            Constraint::Length(3), // status bar
        ])
        .split(f.area());

    draw_tabs(f, app, chunks[0]);

    match app.active_tab {
        Tab::Memory => memory::draw(f, app, chunks[1]),
        Tab::Cpu => cpu::draw(f, app, chunks[1]),
        Tab::Io => io::draw(f, app, chunks[1]),
        Tab::Telemetry => telemetry::draw(f, app, chunks[1]),
    }

    draw_status(f, app, chunks[2]);
}

fn draw_tabs(f: &mut Frame, app: &mut App, area: ratatui::layout::Rect) {
    let titles: Vec<Line> = Tab::all()
        .iter()
        .enumerate()
        .map(|(i, t)| Line::from(format!("{} {}", i + 1, t.title())))
        .collect();

    let block = Block::default().borders(Borders::ALL).title(" knobs ");
    app.tab_rects = compute_tab_hit_areas(block.inner(area), &titles);

    let active_index = Tab::all()
        .iter()
        .position(|t| *t == app.active_tab)
        .unwrap_or(0);

    let tabs = Tabs::new(titles)
        .select(active_index)
        .padding(TAB_PADDING_LEFT, TAB_PADDING_RIGHT)
        .divider(TAB_DIVIDER)
        .block(block)
        .highlight_style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
        .style(Style::default().fg(Color::DarkGray));

    f.render_widget(tabs, area);
}

fn compute_tab_hit_areas(area: Rect, titles: &[Line<'_>]) -> Vec<Rect> {
    if area.is_empty() {
        return Vec::new();
    }

    let mut x = area.x;
    let mut rects = Vec::with_capacity(titles.len());
    let padding_left_width = TAB_PADDING_LEFT.len() as u16;
    let padding_right_width = TAB_PADDING_RIGHT.len() as u16;
    let divider_width = TAB_DIVIDER.len() as u16;

    for (index, title) in titles.iter().enumerate() {
        let tab_start = x;
        let tab_width = padding_left_width
            .saturating_add(title.width() as u16)
            .saturating_add(padding_right_width);

        if tab_start >= area.right() {
            break;
        }

        let width = tab_width.min(area.right().saturating_sub(tab_start));
        rects.push(Rect::new(tab_start, area.y, width, 1));
        x = x.saturating_add(tab_width);

        if index + 1 < titles.len() {
            x = x.saturating_add(divider_width);
        }
    }

    rects
}

fn draw_status(f: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    let mode = if app.privileged {
        Span::styled(
            " root ",
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        Span::styled(
            " read-only ",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
    };

    let msg = app
        .status_message
        .as_deref()
        .unwrap_or("[a] apply  [s] save  [r] revert  [c] copy  [q] quit");

    let line = Line::from(vec![
        mode,
        Span::raw(" │ "),
        Span::styled(msg, Style::default().fg(Color::White)),
    ]);

    let block = Block::default().borders(Borders::ALL);
    let inner = block.inner(area);
    f.render_widget(block, area);
    f.render_widget(ratatui::widgets::Paragraph::new(line), inner);
}
