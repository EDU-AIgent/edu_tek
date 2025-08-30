# EDU.TEK Developer Guide

## Table of Contents
1. [Architecture Overview](#architecture-overview)
2. [Module Breakdown](#module-breakdown)
3. [EDU-System Implementation](#edu-system-implementation)
4. [Audio Engine Details](#audio-engine-details)
5. [UI Framework](#ui-framework)
6. [Extension Points](#extension-points)
7. [Testing Strategy](#testing-strategy)
8. [Performance Considerations](#performance-considerations)
9. [Contributing Guidelines](#contributing-guidelines)
10. [Future Roadmap](#future-roadmap)

## Architecture Overview

EDU.TEK follows a modular architecture that separates concerns while maintaining tight integration between the EDU-System and audio synthesis:

```
┌─────────────────────────────────────────────────────────────┐
│                        main.rs                              │
│                   (Application Entry)                       │
└─────────────────────┬───────────────────────────────────────┘
                      │
┌─────────────────────▼───────────────────────────────────────┐
│                      ui.rs                                  │
│              (Terminal User Interface)                      │
│  ┌─────────────┐ ┌─────────────┐ ┌─────────────────────────┐│
│  │ Grid View   │ │Pattern View │ │    Event Handling       ││
│  └─────────────┘ └─────────────┘ └─────────────────────────┘│
└─────┬───────────────────┬───────────────────┬───────────────┘
      │                   │                   │
┌─────▼─────┐    ┌────────▼────────┐    ┌─────▼─────────────┐
│  grid.rs  │    │  sequencer.rs   │    │    synth.rs       │
│ (Greek    │    │  (Pattern       │    │  (Audio Engine    │
│  Grid)    │    │   Logic)        │    │   & Synthesis)    │
└─────┬─────┘    └────────┬────────┘    └─────┬─────────────┘
      │                   │                   │
      │              ┌────▼────┐              │
      │              │codon.rs │              │
      └──────────────┤(EDU-Sys)├──────────────┘
                     └─────────┘
```

### Core Design Principles

1. **Separation of Concerns**: Each module has a single, well-defined responsibility
2. **EDU-System Integration**: The codon system is the central data model
3. **Real-time Performance**: Audio processing happens in dedicated threads
4. **Extensibility**: Clear interfaces for adding new features
5. **Cross-platform**: Uses standard Rust libraries with platform-specific fallbacks

## Module Breakdown

### main.rs - Application Entry Point

**Purpose**: Initialize the application and handle the main event loop.

**Key Components**:
```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Terminal setup
    let mut terminal = setup_terminal()?;
    
    // Application initialization
    let mut app = App::new()?;
    
    // Main event loop with timing
    let tick_rate = Duration::from_millis(16); // ~60 FPS
    loop {
        if event::poll(tick_rate)? {
            app.handle_event(event::read()?)?;
        }
        app.update()?;
        terminal.draw(|f| app.render(f))?;
        
        if app.should_quit {
            break;
        }
    }
    
    cleanup_terminal(terminal)?;
    Ok(())
}
```

**Key Responsibilities**:
- Terminal initialization and cleanup
- Main event loop timing
- Error handling and graceful shutdown
- Cross-platform terminal setup

### codon.rs - EDU-System Core

**Purpose**: Implements the Enhanced Data Units system with codon definitions and transformations.

**Key Data Structures**:
```rust
#[derive(Debug, Clone, PartialEq)]
pub struct EDUCodon {
    pub name: String,
    pub value: u8,           // 6-bit codon value (0-63)
    pub frequency: f32,      // Audio frequency in Hz
    pub is_phi_gate: bool,   // Special transformation behavior
    pub resonance_class: ResonanceClass,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ResonanceClass {
    Basis,      // Ω (8) - 440Hz - Foundation frequencies
    Phi,        // Φ (9) - 528Hz - Golden ratio transformations
    Sigma,      // Σ,Λ,Δ (24) - 639Hz - Mid-range harmonics
    High,       // Χ,Ψ,Θ (72) - 741Hz - Upper frequency range
}
```

**Key Algorithms**:

1. **6-Bit Binary Conversion**:
```rust
pub fn from_6bit_sequence(numbers: &[u8]) -> Vec<Self> {
    let binary_stream: String = numbers
        .iter()
        .map(|n| format!("{:08b}", n))
        .collect();

    binary_stream
        .chars()
        .collect::<Vec<char>>()
        .chunks(6)  // Process in 6-bit chunks
        .filter_map(|chunk| {
            if chunk.len() == 6 {
                let binary_str: String = chunk.iter().collect();
                if let Ok(value) = u8::from_str_radix(&binary_str, 2) {
                    Some(Self::from_value(value))
                } else {
                    None
                }
            } else {
                None
            }
        })
        .collect()
}
```

2. **Frequency Mapping**:
```rust
fn from_value(value: u8) -> Self {
    match value {
        8 => Self::new("OMEGA", 8, 440.0, false),
        9 => Self::new("PHI", 9, 528.0, true),
        24 => Self::new("SIGMA", 24, 639.0, false),
        72 => Self::new("CHI", 72, 741.0, false),
        _ => Self::new(&format!("D{}", value), value, 440.0, false),
    }
}
```

### grid.rs - Greek Letter Grid System

**Purpose**: Manages the 8x8 Greek letter grid and codon mappings.

**Key Data Structures**:
```rust
pub struct GreekLetterGrid {
    pub grid: [[char; 8]; 8],
    pub edu_mappings: HashMap<char, EDUCodon>,
    pub phi_positions: Vec<(usize, usize)>,
    pub cursor_pos: (usize, usize),
}
```

**Grid Layout Logic**:
The grid is hardcoded based on your EDU-System specification:
```rust
let grid = [
    ['Ω', 'Λ', 'Σ', 'Λ', 'Χ', 'Χ', 'Χ', 'Ψ'],
    ['Ω', 'Ψ', 'Χ', 'Λ', 'Δ', 'Δ', 'Λ', 'Ω'],
    ['Χ', 'Φ', 'Δ', 'Ψ', 'Ω', 'Δ', 'Ψ', 'Ψ'],
    ['Δ', 'Σ', 'Δ', 'Δ', 'Δ', 'Φ', 'Θ', 'Λ'],
    ['Φ', 'Χ', 'Λ', 'Φ', 'Σ', 'Σ', 'Σ', 'Σ'],
    ['Σ', 'Χ', 'Θ', 'Θ', 'Σ', 'Θ', 'Φ', 'Χ'],
    ['Ω', 'Ψ', 'Ω', 'Λ', 'Δ', 'Δ', 'Ω', 'Ω'],
    ['Σ', 'Ω', 'Δ', 'Φ', 'Θ', 'Λ', 'Φ', 'Φ'],
];
```

**Phi-Gate Detection**:
```rust
pub fn find_phi_positions(&self) -> Vec<(usize, usize)> {
    let mut positions = Vec::new();
    for (row, row_data) in self.grid.iter().enumerate() {
        for (col, &letter) in row_data.iter().enumerate() {
            if letter == 'Φ' {
                positions.push((row, col));
            }
        }
    }
    positions
}
```

### synth.rs - Audio Engine and Synthesis

**Purpose**: Real-time audio synthesis with EDU-codon-based sound generation.

**Architecture**:
```rust
pub struct AudioEngine {
    // Audio backend (rodio with fallback)
    _stream: Option<rodio::OutputStream>,
    sink: Option<Arc<Mutex<rodio::Sink>>>,
    
    // Synthesis components
    oscillators: Arc<Mutex<Vec<EDUOscillator>>>,
    sample_rate: f32,
    
    // Phi-gate state
    phi_gate_counter: Arc<Mutex<u32>>,
    global_phase_offset: Arc<Mutex<f32>>,
}
```

**Oscillator Implementation**:
```rust
struct EDUOscillator {
    codon: EDUCodon,
    phase: f32,
    amplitude: f32,
    envelope: EnvelopeGenerator,
    active: bool,
}

impl EDUOscillator {
    fn generate_sample(&mut self, sample_rate: f32) -> f32 {
        let frequency = self.codon.frequency;
        let t = self.phase * 2.0 * std::f32::consts::PI;
        
        // Waveform generation based on resonance class
        let raw_sample = match self.codon.resonance_class {
            ResonanceClass::Basis => t.sin(),
            ResonanceClass::Phi => t.sin() + 0.3 * (t * 1.618).sin(),
            ResonanceClass::Sigma => t.sin() + 0.5 * (t * 2.0).sin() / 2.0,
            ResonanceClass::High => if t.sin() > 0.0 { 0.7 } else { -0.7 },
        };
        
        // Apply envelope
        let envelope_value = self.envelope.process(1.0 / sample_rate);
        
        // Advance phase
        self.phase += frequency / sample_rate;
        if self.phase > 1.0 {
            self.phase -= 1.0;
        }
        
        raw_sample * envelope_value * self.amplitude
    }
}
```

**Phi-Gate Processing**:
```rust
fn handle_phi_gate(&mut self) {
    let mut counter = self.phi_gate_counter.lock().unwrap();
    *counter += 1;
    
    // Reset global phase for synchronization
    *self.global_phase_offset.lock().unwrap() = 0.0;
    
    // Apply phi-gate effects to all oscillators
    let mut oscillators = self.oscillators.lock().unwrap();
    for osc in oscillators.iter_mut() {
        match *counter % 4 {
            0 => osc.phase = 0.0,                    // Phase reset
            1 => osc.amplitude *= 1.618,             // Golden ratio boost
            2 => osc.envelope.trigger_release(),     // Force release
            3 => osc.phase = (*counter as f32) / 100.0, // Phase offset
            _ => {}
        }
    }
}
```

### sequencer.rs - Pattern Logic

**Purpose**: Handles pattern recording, playback, and sequencing logic.

**Key Data Structures**:
```rust
pub struct Sequencer {
    pub patterns: Vec<Pattern>,
    pub current_pattern: usize,
    pub is_playing: bool,
    pub is_recording: bool,
    pub position: usize,
    pub bpm: f32,
    pub steps_per_beat: usize,
}

pub struct Pattern {
    pub name: String,
    pub steps: Vec<PatternStep>,
    pub length: usize,
}

pub struct PatternStep {
    pub codon: Option<EDUCodon>,
    pub velocity: f32,
    pub timing_offset: f32,  // For swing/humanization
}
```

**Timing Calculation**:
```rust
pub fn calculate_step_duration(&self) -> Duration {
    let beats_per_second = self.bpm / 60.0;
    let steps_per_second = beats_per_second * self.steps_per_beat as f32;
    let step_duration_ms = 1000.0 / steps_per_second;
    Duration::from_millis(step_duration_ms as u64)
}
```

### ui.rs - Terminal User Interface

**Purpose**: Manages the terminal-based user interface using ratatui.

**Layout System**:
```rust
fn create_layout(area: Rect) -> Vec<Rect> {
    Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // Header
            Constraint::Min(0),     // Main content
            Constraint::Length(3),  // Status bar
        ])
        .split(area)
}
```

**Grid Rendering**:
```rust
fn render_greek_grid(&self, f: &mut Frame, area: Rect, grid: &GreekLetterGrid) {
    let grid_area = centered_rect(60, 80, area);
    
    // Create grid cells
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints(vec![Constraint::Length(1); 8])
        .split(grid_area);
    
    for (row_idx, row_area) in rows.iter().enumerate() {
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints(vec![Constraint::Length(3); 8])
            .split(*row_area);
        
        for (col_idx, col_area) in cols.iter().enumerate() {
            let letter = grid.grid[row_idx][col_idx];
            let style = if (row_idx, col_idx) == grid.cursor_pos {
                Style::default().bg(Color::Yellow).fg(Color::Black)
            } else if grid.is_phi_position(row_idx, col_idx) {
                Style::default().fg(Color::Magenta)
            } else {
                Style::default().fg(Color::White)
            };
            
            let cell = Paragraph::new(letter.to_string())
                .style(style)
                .alignment(Alignment::Center);
            f.render_widget(cell, *col_area);
        }
    }
}
```

## EDU-System Implementation

### Codon Transformation Pipeline

The EDU-System transformation follows this pipeline:

1. **Input**: User interaction (cursor position, key press)
2. **Grid Lookup**: Convert position to Greek letter
3. **Codon Mapping**: Greek letter → EDU codon value
4. **Frequency Calculation**: Codon value → audio frequency
5. **Synthesis**: Generate audio with codon-specific characteristics
6. **Phi-Gate Processing**: Apply special transformations if applicable

### Binary Encoding Details

The 6-bit system works as follows:

```
Input Number: 72
Binary: 1001000 (7 bits, truncate to 6: 001000)
Decimal: 8
Greek Letter: Ω
Frequency: 440Hz
Resonance Class: Basis
```

### Phi-Gate Mathematics

Phi-gates use the golden ratio (φ = 1.618...) for transformations:

```rust
const PHI: f32 = 1.618033988749;

fn apply_phi_transformation(value: f32) -> f32 {
    match transformation_type {
        PhiType::Amplitude => value * PHI,
        PhiType::Frequency => value / PHI,
        PhiType::Phase => (value * PHI) % (2.0 * PI),
        PhiType::Time => value * (1.0 / PHI),
    }
}
```

## Audio Engine Details

### Real-time Audio Processing

The audio engine uses a producer-consumer pattern:

1. **UI Thread**: Handles user input, updates oscillator states
2. **Audio Thread**: Generates samples, mixes oscillators
3. **Shared State**: Thread-safe communication via Arc<Mutex<>>

### Sample Generation Pipeline

```rust
fn generate_audio_block(&mut self, buffer: &mut [f32]) {
    for sample in buffer.iter_mut() {
        let mut mixed_sample = 0.0;
        
        // Process all active oscillators
        for oscillator in &mut self.oscillators {
            if oscillator.active {
                mixed_sample += oscillator.generate_sample(self.sample_rate);
            }
        }
        
        // Apply master volume and limiting
        *sample = (mixed_sample * self.master_volume).clamp(-1.0, 1.0);
    }
}
```

### Envelope Generation

ADSR envelope implementation:

```rust
pub struct EnvelopeGenerator {
    attack: f32,
    decay: f32,
    sustain: f32,
    release: f32,
    stage: EnvelopeStage,
    time: f32,
}

impl EnvelopeGenerator {
    pub fn process(&mut self, dt: f32) -> f32 {
        self.time += dt;
        
        match self.stage {
            EnvelopeStage::Attack => {
                let progress = (self.time / self.attack).min(1.0);
                if progress >= 1.0 {
                    self.stage = EnvelopeStage::Decay;
                    self.time = 0.0;
                }
                progress
            }
            // ... other stages
        }
    }
}
```

## UI Framework

### Event Handling Architecture

```rust
pub enum AppEvent {
    Key(KeyEvent),
    Tick,
    Audio(AudioEvent),
    Sequencer(SequencerEvent),
}

impl App {
    pub fn handle_event(&mut self, event: AppEvent) -> Result<()> {
        match event {
            AppEvent::Key(key) => self.handle_key_event(key)?,
            AppEvent::Tick => self.update()?,
            AppEvent::Audio(audio_event) => self.handle_audio_event(audio_event)?,
            AppEvent::Sequencer(seq_event) => self.handle_sequencer_event(seq_event)?,
        }
        Ok(())
    }
}
```

### State Management

The application uses a centralized state pattern:

```rust
pub struct AppState {
    pub mode: AppMode,
    pub grid: GreekLetterGrid,
    pub sequencer: Sequencer,
    pub audio_engine: AudioEngine,
    pub ui_state: UIState,
}

pub enum AppMode {
    GridView,
    PatternView,
    Menu,
    Help,
}
```

## Extension Points

### Adding New Codon Types

To add new codon types:

1. **Extend ResonanceClass enum**:
```rust
pub enum ResonanceClass {
    Basis,
    Phi,
    Sigma,
    High,
    Custom(String),  // New custom type
}
```

2. **Update frequency mapping**:
```rust
fn get_frequency(&self) -> f32 {
    match self.resonance_class {
        ResonanceClass::Custom(ref name) => {
            // Custom frequency calculation
            self.calculate_custom_frequency(name)
        }
        // ... existing cases
    }
}
```

3. **Add waveform generation**:
```rust
fn generate_waveform(&self, phase: f32) -> f32 {
    match self.resonance_class {
        ResonanceClass::Custom(ref name) => {
            self.generate_custom_waveform(name, phase)
        }
        // ... existing cases
    }
}
```

### Plugin System Architecture

Future plugin system design:

```rust
pub trait EDUPlugin {
    fn name(&self) -> &str;
    fn process_codon(&mut self, codon: &EDUCodon) -> Option<EDUCodon>;
    fn process_audio(&mut self, input: &[f32], output: &mut [f32]);
    fn handle_phi_gate(&mut self, gate_type: PhiGateType);
}

pub struct PluginManager {
    plugins: Vec<Box<dyn EDUPlugin>>,
}
```

### Custom Grid Layouts

To support custom grid layouts:

```rust
pub trait GridLayout {
    fn get_letter_at(&self, row: usize, col: usize) -> Option<char>;
    fn get_phi_positions(&self) -> Vec<(usize, usize)>;
    fn dimensions(&self) -> (usize, usize);
}

pub struct CustomGrid {
    layout: Box<dyn GridLayout>,
}
```

## Testing Strategy

### Unit Tests

Each module includes comprehensive unit tests:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_codon_frequency_mapping() {
        let omega = EDUCodon::from_value(8);
        assert_eq!(omega.frequency, 440.0);
        assert_eq!(omega.resonance_class, ResonanceClass::Basis);
    }

    #[test]
    fn test_phi_gate_behavior() {
        let mut engine = AudioEngine::new_silent();
        engine.trigger_codon(&EDUCodon::from_value(9), 1.0);
        // Verify phi-gate effects
    }
}
```

### Integration Tests

Test complete workflows:

```rust
#[test]
fn test_pattern_recording_playback() {
    let mut app = App::new().unwrap();
    
    // Start recording
    app.sequencer.start_recording();
    
    // Trigger some codons
    app.trigger_codon_at(2, 1); // Phi-gate
    app.trigger_codon_at(0, 0); // Omega
    
    // Stop recording and verify pattern
    app.sequencer.stop_recording();
    assert_eq!(app.sequencer.current_pattern().steps.len(), 2);
}
```

### Audio Testing

Audio tests use mock backends:

```rust
struct MockAudioBackend {
    samples: Vec<f32>,
}

impl AudioBackend for MockAudioBackend {
    fn play_samples(&mut self, samples: &[f32]) {
        self.samples.extend_from_slice(samples);
    }
}
```

## Performance Considerations

### Memory Management

- **Oscillator Pooling**: Reuse oscillator objects to avoid allocation
- **Pattern Caching**: Cache frequently used patterns
- **Audio Buffer Management**: Use ring buffers for real-time audio

### CPU Optimization

- **SIMD Instructions**: Use for audio processing where available
- **Lookup Tables**: Pre-calculate sine waves and envelopes
- **Thread Affinity**: Pin audio thread to dedicated CPU core

### Latency Optimization

- **Buffer Sizes**: Configurable audio buffer sizes (64-1024 samples)
- **Priority Scheduling**: Real-time priority for audio thread
- **Lock-free Communication**: Use atomic operations where possible

## Contributing Guidelines

### Code Style

- Follow Rust standard formatting (`cargo fmt`)
- Use `cargo clippy` for linting
- Document all public APIs
- Include unit tests for new features

### Commit Messages

Use conventional commit format:
```
feat(audio): add new resonance class for custom codons
fix(ui): resolve cursor positioning bug in grid view
docs(readme): update installation instructions
```

### Pull Request Process

1. Fork the repository
2. Create feature branch: `git checkout -b feature/new-codon-type`
3. Make changes with tests
4. Update documentation
5. Submit pull request with description

### Code Review Checklist

- [ ] Code follows Rust best practices
- [ ] All tests pass
- [ ] Documentation updated
- [ ] Performance impact considered
- [ ] EDU-System concepts correctly implemented

## Future Roadmap

### Short-term (Next Release)

- **MIDI Support**: Input/output for hardware controllers
- **Project Save/Load**: Persistent storage for patterns and settings
- **Advanced Pattern Editing**: Copy/paste, quantization, swing
- **Audio Effects**: Reverb, delay, filtering

### Medium-term (6 months)

- **Multi-track Sequencing**: Multiple pattern layers
- **Real-time Recording**: Audio input recording
- **Plugin System**: LV2/VST plugin hosting
- **Network Sync**: Multi-device synchronization

### Long-term (1+ years)

- **Visual Programming**: Node-based codon transformation
- **Machine Learning**: AI-assisted pattern generation
- **VR Interface**: 3D grid manipulation
- **Distributed Computing**: Cloud-based synthesis

### Research Areas

- **Advanced EDU Transformations**: New codon manipulation algorithms
- **Psychoacoustic Modeling**: Perceptually-based frequency mappings
- **Quantum Computing**: Quantum codon superposition states
- **Biometric Integration**: Heart rate/brainwave-driven synthesis

## Debugging and Profiling

### Debug Builds

Enable debug logging:
```bash
RUST_LOG=debug cargo run
```

### Performance Profiling

Use `perf` on Linux:
```bash
cargo build --release
perf record --call-graph=dwarf ./target/release/edu_tek
perf report
```

### Memory Profiling

Use `valgrind` with Rust:
```bash
cargo build
valgrind --tool=memcheck ./target/debug/edu_tek
```

### Audio Debugging

Enable audio debug mode:
```rust
let mut engine = AudioEngine::new()?;
engine.enable_debug_mode();  // Logs audio events
```

---

This developer guide provides the foundation for understanding and extending EDU.TEK. The modular architecture and clear extension points make it straightforward to add new features while maintaining the core EDU-System philosophy.

*"Code is poetry, and EDU.TEK is a symphony of mathematical linguistics."*
