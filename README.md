# EDU.TEK - Enhanced Data Units Tracker

A revolutionary music tracker that transforms the EDU-System's 6-bit codon engine into an interactive musical experience through an 8x8 Greek letter grid interface.

## What is EDU.TEK?

EDU.TEK bridges the gap between mathematical linguistics and musical expression by mapping Enhanced Data Units (EDU codons) to specific frequencies and musical behaviors. Each Greek letter in the grid represents a unique codon with its own sonic characteristics, creating a new form of musical language based on your EDU-System.

### Core Concept

- **Greek Letter Grid**: 8x8 matrix of Greek letters (Ω, Λ, Σ, Δ, Φ, Χ, Ψ, Θ)
- **EDU Codons**: Each letter maps to specific frequency and behavior patterns
- **Phi-Gates**: Special Φ positions that trigger unique musical transformations
- **Real-time Synthesis**: Direct codon-to-audio conversion with pattern sequencing

## Quick Start

### Prerequisites

**Ubuntu/Debian:**
```bash
sudo apt update
sudo apt install build-essential libasound2-dev pkg-config curl
```

**Fedora/RHEL:**
```bash
sudo dnf install gcc alsa-lib-devel pkgconfig curl
```

**macOS:**
```bash
# Install Homebrew if not already installed
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"
brew install portaudio pkg-config
```

### Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
```

### Build and Run

```bash
git clone <repository-url>
cd edu_tek
cargo build --release
cargo run
```

## Basic Usage

### Navigation
- **Arrow Keys**: Move cursor through Greek grid
- **Enter**: Trigger codon at cursor position
- **Space**: Start/stop pattern playback
- **Tab**: Switch between grid and pattern views
- **Esc**: Access main menu
- **F1**: Show help
- **Ctrl+Q**: Quit

### Greek Letter Meanings

| Letter | Codon Value | Frequency | Class | Description |
|--------|-------------|-----------|-------|-------------|
| Ω | 8 | 440Hz | Basis | Foundation frequency, pure sine wave |
| Φ | 9 | 528Hz | Phi-Gate | Special transformative behavior |
| Σ,Λ,Δ | 24 | 639Hz | Sigma | Mid-range harmonic content |
| Χ,Ψ,Θ | 72 | 741Hz | High | Complex waveforms, upper frequencies |

### Phi-Gate Behavior

When you trigger a Φ (Phi) position, special musical events occur:
- Phase synchronization of all active oscillators
- Golden ratio (1.618) amplitude modulation
- Harmonic filtering effects
- Pattern transformation triggers

## EDU-System Integration

EDU.TEK implements your 6-bit codon transformation system:

1. **Binary Encoding**: Each Greek letter represents specific binary patterns
2. **Frequency Mapping**: Codon values directly determine audio frequencies
3. **Resonance Classes**: Letters grouped by harmonic relationships
4. **Transformation Logic**: Phi-gates trigger codon sequence modifications

### Example Codon Sequence

```
Grid Position: (2,1) = Φ
Binary: 001001 (9 in decimal)
Frequency: 528Hz
Behavior: Phi-gate activation
Result: Harmonic transformation of active patterns
```

## Project Structure

```
edu_tek/
├── src/
│   ├── main.rs          # Application entry point
│   ├── codon.rs         # EDU codon definitions and logic
│   ├── grid.rs          # Greek letter grid implementation
│   ├── synth.rs         # Audio synthesis engine
│   ├── sequencer.rs     # Pattern recording and playback
│   └── ui.rs            # Terminal user interface
├── Cargo.toml           # Rust dependencies
├── README.md            # This file
├── USER_GUIDE.md        # Detailed usage instructions
├── DEVELOPER.md         # Code architecture and extension guide
└── EXAMPLES.md          # Sample sessions and use cases
```

## Features

### Current Implementation
- ✅ 8x8 Greek letter grid navigation
- ✅ Real-time codon-to-audio synthesis
- ✅ Basic pattern recording and playback
- ✅ Phi-gate special behavior
- ✅ Terminal-based interface
- ✅ Cross-platform audio support (with fallback)

### Planned Features
- 🔄 Advanced pattern editing
- 🔄 Project save/load functionality
- 🔄 MIDI controller support
- 🔄 Plugin system for custom effects
- 🔄 Multi-track arrangement view
- 🔄 Real-time audio recording

## Philosophy

EDU.TEK follows the "tek" philosophy of being a lightweight, pop-up scratchpad for musical experimentation. It's designed to be:

- **Immediate**: Launch quickly, start making music instantly
- **Focused**: Core functionality without bloat
- **Unique**: Based on your innovative EDU-System linguistic framework
- **Educational**: Demonstrates codon-to-music transformation concepts

## Installation Verification

After installation, test that everything works:

```bash
# Test the build
cargo build --release

# Test the application (will show audio error in headless environments - this is normal)
cargo run --release
```

**Expected Behavior:**
- In **desktop environments**: Application launches with audio support
- In **headless/server environments**: Shows "No such device or address" error but continues in silent mode
- **Silent mode**: All visual features work, no audio output (perfect for learning the interface)

## Troubleshooting

### Audio Issues

**"No such device or address" Error:**
```
Error: No such device or address (os error 6)
```
- **This is normal** in headless environments (servers, containers, SSH sessions)
- EDU.TEK automatically falls back to silent mode
- All visual features work perfectly for learning the interface
- Audio will work when run in desktop environments with audio hardware

**No Sound in Desktop Environment:**
- Verify system audio is working: `speaker-test -c 2`
- Check audio drivers are installed
- Try different audio backend if available
- Close other audio applications that might block access

### Build Issues
- Ensure all system dependencies are installed
- Update Rust: `rustup update` 
- Clean build: `cargo clean && cargo build`
- Source Rust environment: `source ~/.cargo/env`

### Performance
- EDU.TEK is optimized for real-time performance
- If experiencing latency, close other audio applications
- Terminal size affects UI rendering - use at least 80x24
- Use release build for better performance: `cargo run --release`

## Contributing

See [DEVELOPER.md](DEVELOPER.md) for:
- Code architecture overview
- Extension points for new features
- Contribution guidelines
- Testing procedures

## Documentation

- **[USER_GUIDE.md](USER_GUIDE.md)**: Complete interface and EDU-System explanation
- **[DEVELOPER.md](DEVELOPER.md)**: Technical architecture and development guide
- **[EXAMPLES.md](EXAMPLES.md)**: Sample sessions and creative techniques

## License

[Specify your preferred license]

## Acknowledgments

Built on the innovative EDU-System framework for linguistic-mathematical transformation, bringing codon-based communication into the realm of musical expression.

---

*"Where language meets music, codons become melodies."*
