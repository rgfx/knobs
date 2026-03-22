use anyhow::Result;
use crossterm::{
    event::{
        self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind, MouseEventKind,
    },
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Position, Rect},
    Terminal,
};
use std::io;
use std::time::{Duration, Instant};

use crate::kernel::KernelState;
use crate::ui;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tab {
    Memory,
    Cpu,
    Io,
    Telemetry,
}

impl Tab {
    pub fn all() -> &'static [Tab] {
        &[Tab::Memory, Tab::Cpu, Tab::Io, Tab::Telemetry]
    }

    pub fn title(&self) -> &'static str {
        match self {
            Tab::Memory => "Memory",
            Tab::Cpu => "CPU",
            Tab::Io => "IO",
            Tab::Telemetry => "Telemetry",
        }
    }
}

pub struct App {
    pub privileged: bool,
    pub active_tab: Tab,
    pub state: KernelState,
    pub original_state: KernelState,
    pub should_quit: bool,
    pub status_message: Option<String>,
    /// Populated by ui::draw each frame from the rendered tab geometry.
    pub tab_rects: Vec<Rect>,
}

impl App {
    pub fn new(privileged: bool) -> Self {
        let state = KernelState::read();
        let original_state = state.clone();
        Self {
            privileged,
            active_tab: Tab::Memory,
            state,
            original_state,
            should_quit: false,
            status_message: None,
            tab_rects: Vec::new(),
        }
    }

    pub fn run(&mut self) -> Result<()> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
        let backend = CrosstermBackend::new(stdout);
        let mut terminal = Terminal::new(backend)?;

        let tick_rate = Duration::from_secs(1);
        let mut last_tick = Instant::now();

        loop {
            terminal.draw(|f| ui::draw(f, self))?;

            let timeout = tick_rate.saturating_sub(last_tick.elapsed());
            if event::poll(timeout)? {
                match event::read()? {
                    Event::Key(key) if key.kind == KeyEventKind::Press => {
                        self.handle_key(key.code);
                    }
                    Event::Mouse(mouse) => {
                        self.handle_mouse(mouse.kind, mouse.column, mouse.row);
                    }
                    _ => {}
                }
            }

            if last_tick.elapsed() >= tick_rate {
                self.on_tick();
                last_tick = Instant::now();
            }

            if self.should_quit {
                break;
            }
        }

        disable_raw_mode()?;
        execute!(
            terminal.backend_mut(),
            LeaveAlternateScreen,
            DisableMouseCapture
        )?;
        terminal.show_cursor()?;
        Ok(())
    }

    fn handle_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('q') | KeyCode::Char('Q') => self.should_quit = true,
            KeyCode::Tab => self.next_tab(),
            KeyCode::BackTab => self.prev_tab(),
            KeyCode::Char('1') => self.active_tab = Tab::Memory,
            KeyCode::Char('2') => self.active_tab = Tab::Cpu,
            KeyCode::Char('3') => self.active_tab = Tab::Io,
            KeyCode::Char('4') => self.active_tab = Tab::Telemetry,
            KeyCode::Char('a') => self.apply(),
            KeyCode::Char('s') => self.save(),
            KeyCode::Char('r') => self.revert(),
            KeyCode::Char('c') => self.copy_to_clipboard(),
            _ => {}
        }
    }

    fn handle_mouse(&mut self, kind: MouseEventKind, column: u16, row: u16) {
        if kind != MouseEventKind::Down(event::MouseButton::Left) {
            return;
        }

        let position = Position { x: column, y: row };
        for (i, rect) in self.tab_rects.iter().enumerate() {
            if rect.contains(position) {
                if let Some(tab) = Tab::all().get(i) {
                    self.active_tab = *tab;
                }
                break;
            }
        }
    }

    fn next_tab(&mut self) {
        self.active_tab = match self.active_tab {
            Tab::Memory => Tab::Cpu,
            Tab::Cpu => Tab::Io,
            Tab::Io => Tab::Telemetry,
            Tab::Telemetry => Tab::Memory,
        };
    }

    fn prev_tab(&mut self) {
        self.active_tab = match self.active_tab {
            Tab::Memory => Tab::Telemetry,
            Tab::Cpu => Tab::Memory,
            Tab::Io => Tab::Cpu,
            Tab::Telemetry => Tab::Io,
        };
    }

    fn apply(&mut self) {
        if !self.privileged {
            self.status_message = Some("Read-only mode — run with sudo to apply".into());
            return;
        }
        match self.state.apply() {
            Ok(_) => self.status_message = Some("Applied".into()),
            Err(e) => self.status_message = Some(format!("Error: {e}")),
        }
    }

    fn save(&mut self) {
        if !self.privileged {
            self.status_message = Some("Read-only mode — use Copy to get the config".into());
            return;
        }
        match crate::persist::save(&self.state) {
            Ok(_) => self.status_message = Some("Saved to /etc/sysctl.d/99-knobs.conf".into()),
            Err(e) => self.status_message = Some(format!("Error: {e}")),
        }
    }

    fn revert(&mut self) {
        self.state = self.original_state.clone();
        if self.privileged {
            let _ = self.state.apply();
        }
        self.status_message = Some("Reverted to original values".into());
    }

    fn copy_to_clipboard(&mut self) {
        let config = crate::persist::to_sysctl_config(&self.state);
        match wl_clipboard_rs::copy::Options::new().copy(
            wl_clipboard_rs::copy::Source::Bytes(config.into_bytes().into()),
            wl_clipboard_rs::copy::MimeType::Text,
        ) {
            Ok(_) => self.status_message = Some("Copied to clipboard".into()),
            Err(e) => self.status_message = Some(format!("Clipboard error: {e}")),
        }
    }

    fn on_tick(&mut self) {
        self.state.refresh_telemetry();
    }
}
