
use crate::grid::{Direction, GreekLetterGrid};
use crate::sequencer::Sequencer;
use crate::synth::AudioEngine;
use anyhow::Result;
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    layout::{Alignment, Constraint, Direction as LayoutDirection, Layout, Rect},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, Borders, Clear, Paragraph, Row, Table},
    Frame,
};

pub struct App {
    pub grid: GreekLetterGrid,
    pub sequencer: Sequencer,
    pub audio_engine: AudioEngine,
    pub mode: AppMode,
    pub show_help: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AppMode {
    Grid,
    Sequencer,
    Help,
}

impl App {
    pub fn new() -> Self {
        // Try to create audio engine, but fall back to silent mode if it fails
        let audio_engine = match AudioEngine::new() {
            Ok(engine) => engine,
            Err(e) => {
                eprintln!("Warning: Failed to initialize audio engine: {}. Running in silent mode.", e);
                AudioEngine::new_silent()
            }
        };
        
        Self {
            grid: GreekLetterGrid::new(),
            sequencer: Sequencer::new(),
            audio_engine,
            mode: AppMode::Grid,
            show_help: false,
        }
    }

    pub fn draw(&mut self, f: &mut Frame) {
        let chunks = Layout::default()
            .direction(LayoutDirection::Vertical)
            .constraints([
                Constraint::Length(3),  // Header
                Constraint::Min(0),     // Main content
                Constraint::Length(3),  // Status bar
            ])
            .split(f.area());

        // Header
        let header = Paragraph::new("EDU.TEK - Enhanced Data Units Tracker")
            .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
            .alignment(Alignment::Center)
            .block(Block::default().borders(Borders::ALL));
        f.render_widget(header, chunks[0]);

        // Main content
        match self.mode {
            AppMode::Grid => self.draw_grid_view(f, chunks[1]),
            AppMode::Sequencer => self.draw_sequencer_view(f, chunks[1]),
            AppMode::Help => self.draw_help_view(f, chunks[1]),
        }

        // Status bar
        let status = self.create_status_bar();
        f.render_widget(status, chunks[2]);

        // Help overlay
        if self.show_help {
            self.draw_help_overlay(f, f.area());
        }
    }

    fn draw_grid_view(&self, f: &mut Frame, area: Rect) {
        let chunks = Layout::default()
            .direction(LayoutDirection::Horizontal)
            .constraints([Constraint::Min(0), Constraint::Length(30)])
            .split(area);

        // Greek letter grid
        let mut rows = Vec::new();
        for (row_idx, row) in self.grid.grid.iter().enumerate() {
            let cells: Vec<String> = row
                .iter()
                .enumerate()
                .map(|(col_idx, &letter)| {
                    if row_idx == self.grid.cursor_row && col_idx == self.grid.cursor_col {
                        format!("[{}]", letter)
                    } else if self.grid.is_phi_position(row_idx, col_idx) {
                        format!("*{}*", letter)
                    } else {
                        format!(" {} ", letter)
                    }
                })
                .collect();
            rows.push(Row::new(cells));
        }

        let grid_table = Table::new(rows, [Constraint::Length(4); 8])
            .block(
                Block::default()
                    .title("Greek Letter Grid (Arrow keys to navigate, Enter to trigger)")
                    .borders(Borders::ALL),
            )
            .style(Style::default().fg(Color::White));

        f.render_widget(grid_table, chunks[0]);

        // Info panel
        let info_text = if let Some(codon) = self.grid.get_current_codon() {
            format!(
                "Current: {}\nFreq: {:.1} Hz\nValue: {}\nClass: {:?}\nPhi-gate: {}",
                codon.name,
                codon.frequency,
                codon.value,
                codon.resonance_class,
                if codon.is_phi_gate { "Yes" } else { "No" }
            )
        } else {
            "No codon selected".to_string()
        };

        let info_panel = Paragraph::new(info_text)
            .block(Block::default().title("Codon Info").borders(Borders::ALL))
            .style(Style::default().fg(Color::Yellow));

        f.render_widget(info_panel, chunks[1]);
    }

    fn draw_sequencer_view(&self, f: &mut Frame, area: Rect) {
        let pattern = self.sequencer.get_current_pattern();
        
        let mut step_displays = Vec::new();
        for (i, step) in pattern.steps.iter().enumerate() {
            let display = if i == pattern.current_step {
                if step.active {
                    format!("[●]")
                } else {
                    format!("[ ]")
                }
            } else if step.active {
                format!(" ● ")
            } else {
                format!(" ○ ")
            };
            step_displays.push(display);
        }

        // Split into rows of 8 steps each
        let mut rows = Vec::new();
        for chunk in step_displays.chunks(8) {
            rows.push(Row::new(chunk.to_vec()));
        }

        let sequencer_table = Table::new(rows, [Constraint::Length(4); 8])
            .block(
                Block::default()
                    .title(format!(
                        "Sequencer - BPM: {:.0} - {} - Step {}/{}",
                        pattern.bpm,
                        if pattern.is_playing { "Playing" } else { "Stopped" },
                        pattern.current_step + 1,
                        pattern.length
                    ))
                    .borders(Borders::ALL),
            )
            .style(Style::default().fg(Color::Green));

        f.render_widget(sequencer_table, area);
    }

    fn draw_help_view(&self, f: &mut Frame, area: Rect) {
        let help_text = vec![
            Line::from("EDU.TEK Help"),
            Line::from(""),
            Line::from("Grid Mode:"),
            Line::from("  Arrow Keys - Navigate grid"),
            Line::from("  Enter      - Trigger codon"),
            Line::from("  Space      - Play/Pause sequencer"),
            Line::from("  R          - Start/Stop recording"),
            Line::from(""),
            Line::from("Sequencer Mode:"),
            Line::from("  Arrow Keys - Navigate steps"),
            Line::from("  Enter      - Toggle step"),
            Line::from("  Space      - Play/Pause"),
            Line::from(""),
            Line::from("Global:"),
            Line::from("  Tab        - Switch modes"),
            Line::from("  H          - Toggle help"),
            Line::from("  Q          - Quit"),
            Line::from(""),
            Line::from("Phi-gates (Φ) marked with * have special behavior"),
        ];

        let help_paragraph = Paragraph::new(help_text)
            .block(Block::default().title("Help").borders(Borders::ALL))
            .style(Style::default().fg(Color::Cyan));

        f.render_widget(help_paragraph, area);
    }

    fn draw_help_overlay(&self, f: &mut Frame, area: Rect) {
        let popup_area = centered_rect(60, 70, area);
        f.render_widget(Clear, popup_area);
        self.draw_help_view(f, popup_area);
    }

    fn create_status_bar(&self) -> Paragraph {
        let pattern = self.sequencer.get_current_pattern();
        let status_text = format!(
            "Mode: {:?} | BPM: {:.0} | {} | Recording: {} | Press H for help",
            self.mode,
            pattern.bpm,
            if pattern.is_playing { "Playing" } else { "Stopped" },
            if self.sequencer.recording { "ON" } else { "OFF" }
        );

        Paragraph::new(status_text)
            .style(Style::default().fg(Color::Yellow))
            .block(Block::default().borders(Borders::ALL))
    }

    pub fn handle_input(&mut self, key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Char('h') => {
                self.show_help = !self.show_help;
            }
            KeyCode::Tab => {
                self.mode = match self.mode {
                    AppMode::Grid => AppMode::Sequencer,
                    AppMode::Sequencer => AppMode::Grid,
                    AppMode::Help => AppMode::Grid,
                };
            }
            _ => {
                if self.show_help {
                    self.show_help = false;
                } else {
                    match self.mode {
                        AppMode::Grid => self.handle_grid_input(key)?,
                        AppMode::Sequencer => self.handle_sequencer_input(key)?,
                        AppMode::Help => self.mode = AppMode::Grid,
                    }
                }
            }
        }
        Ok(())
    }

    fn handle_grid_input(&mut self, key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Up => self.grid.move_cursor(Direction::Up),
            KeyCode::Down => self.grid.move_cursor(Direction::Down),
            KeyCode::Left => self.grid.move_cursor(Direction::Left),
            KeyCode::Right => self.grid.move_cursor(Direction::Right),
            KeyCode::Enter => {
                if let Some(codon) = self.grid.get_current_codon() {
                    self.audio_engine.trigger_codon(codon, 0.8);
                    
                    // Record if recording is active
                    if self.sequencer.recording {
                        self.sequencer.record_codon(codon.clone(), 0.8);
                    }
                }
            }
            KeyCode::Char(' ') => {
                let pattern = self.sequencer.get_current_pattern_mut();
                if pattern.is_playing {
                    pattern.pause();
                } else {
                    pattern.play();
                }
            }
            KeyCode::Char('r') => {
                if self.sequencer.recording {
                    self.sequencer.stop_recording();
                } else {
                    self.sequencer.start_recording();
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn handle_sequencer_input(&mut self, key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Char(' ') => {
                let pattern = self.sequencer.get_current_pattern_mut();
                if pattern.is_playing {
                    pattern.pause();
                } else {
                    pattern.play();
                }
            }
            KeyCode::Enter => {
                // Toggle current step
                let current_step = self.sequencer.get_current_pattern().current_step;
                self.sequencer.get_current_pattern_mut().toggle_step(current_step);
            }
            _ => {}
        }
        Ok(())
    }

    pub fn update(&mut self) -> Result<()> {
        // Update sequencer and trigger sounds
        if let Some(step) = self.sequencer.update() {
            if let Some(codon) = &step.codon {
                self.audio_engine.trigger_codon(codon, step.velocity);
            }
        }
        Ok(())
    }
}

// Helper function to create centered rectangle
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(LayoutDirection::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(LayoutDirection::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
