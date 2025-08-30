# EDU.TEK User Guide

## Table of Contents
1. [Understanding the EDU-System](#understanding-the-edu-system)
2. [The Greek Letter Grid](#the-greek-letter-grid)
3. [Interface Overview](#interface-overview)
4. [Basic Operations](#basic-operations)
5. [Pattern Creation](#pattern-creation)
6. [Advanced Techniques](#advanced-techniques)
7. [Troubleshooting](#troubleshooting)

## Understanding the EDU-System

### What are EDU Codons?

Enhanced Data Units (EDU) are the fundamental building blocks of a linguistic-mathematical system that transforms information into structured patterns. In EDU.TEK, these codons become musical elements:

- **Codon**: A 6-bit binary sequence representing a specific value
- **Frequency Mapping**: Each codon value corresponds to a specific audio frequency
- **Resonance Classes**: Codons are grouped by harmonic relationships
- **Transformation Rules**: Special codons (like Phi-gates) trigger pattern modifications

### The 6-Bit System

Every interaction in EDU.TEK is based on 6-bit binary sequences:

```
Binary: 001001 → Decimal: 9 → Greek: Φ → Frequency: 528Hz
Binary: 001000 → Decimal: 8 → Greek: Ω → Frequency: 440Hz
Binary: 011000 → Decimal: 24 → Greek: Σ → Frequency: 639Hz
Binary: 1001000 → Decimal: 72 → Greek: Χ → Frequency: 741Hz
```

### Resonance Classes

The EDU-System organizes codons into four resonance classes:

1. **Basis (8)** - Foundation frequencies, pure tones
2. **Phi (9)** - Transformative gates with special behavior
3. **Sigma (24)** - Mid-range harmonics with complex overtones
4. **High (72)** - Upper frequency range with rich harmonic content

## The Greek Letter Grid

### Grid Layout

The 8x8 Greek letter grid is the heart of EDU.TEK:

```
Ω Λ Σ Λ Χ Χ Χ Ψ
Ω Ψ Χ Λ Δ Δ Λ Ω
Χ Φ Δ Ψ Ω Δ Ψ Ψ
Δ Σ Δ Δ Δ Φ Θ Λ
Φ Χ Λ Φ Σ Σ Σ Σ
Σ Χ Θ Θ Σ Θ Φ Χ
Ω Ψ Ω Λ Δ Δ Ω Ω
Σ Ω Δ Φ Θ Λ Φ Φ
```

### Letter Meanings and Properties

| Greek Letter | Name | Codon Value | Frequency | Waveform | Musical Character |
|--------------|------|-------------|-----------|----------|-------------------|
| **Ω** | Omega | 8 | 440Hz | Pure Sine | Foundation tone, stable |
| **Λ** | Lambda | 24 | 639Hz | Sawtooth | Rising energy, bright |
| **Σ** | Sigma | 24 | 639Hz | Sawtooth | Structured, rhythmic |
| **Δ** | Delta | 24 | 639Hz | Sawtooth | Change, transformation |
| **Φ** | Phi | 9 | 528Hz | Complex | Golden ratio, special gates |
| **Χ** | Chi | 72 | 741Hz | Square-ish | Sharp, percussive |
| **Ψ** | Psi | 72 | 741Hz | Square-ish | Mysterious, ethereal |
| **Θ** | Theta | 72 | 741Hz | Square-ish | Rhythmic, pulsing |

### Phi-Gate Positions

Φ (Phi) letters appear at specific grid positions and have special properties:
- **(2,1)**: Primary transformation gate
- **(3,5)**: Harmonic resonance point
- **(4,0)**: Pattern reset trigger
- **(4,3)**: Golden ratio modulation
- **(5,6)**: Frequency cascade
- **(7,3)**: Sequence termination
- **(7,6)**: Dual phi-gate
- **(7,7)**: Master phi-gate

When triggered, Phi-gates cause:
- Phase synchronization of all active oscillators
- Golden ratio (1.618) amplitude scaling
- Harmonic filtering effects
- Pattern sequence modifications

## Interface Overview

### Main Screen Layout

```
┌─────────────────────────────────────────────────────────────┐
│ EDU.TEK - Enhanced Data Units Tracker                      │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  Greek Grid View:                                           │
│  ┌─────────────────┐  ┌─────────────────┐                  │
│  │ Ω Λ Σ Λ Χ Χ Χ Ψ │  │ Pattern View:   │                  │
│  │ Ω Ψ Χ Λ Δ Δ Λ Ω │  │ ████░░░░████░░░░ │                  │
│  │ Χ[Φ]Δ Ψ Ω Δ Ψ Ψ │  │ ░░░░████░░░░████ │                  │
│  │ Δ Σ Δ Δ Δ Φ Θ Λ │  │ ████░░░░████░░░░ │                  │
│  │ Φ Χ Λ Φ Σ Σ Σ Σ │  │ ░░░░████░░░░████ │                  │
│  │ Σ Χ Θ Θ Σ Θ Φ Χ │  │                 │                  │
│  │ Ω Ψ Ω Λ Δ Δ Ω Ω │  └─────────────────┘                  │
│  │ Σ Ω Δ Φ Θ Λ Φ Φ │                                        │
│  └─────────────────┘                                        │
│                                                             │
├─────────────────────────────────────────────────────────────┤
│ Mode: Grid | BPM: 120 | Playing: ● | Pattern: 1 | Pos: 4   │
└─────────────────────────────────────────────────────────────┘
```

### Status Bar Information

- **Mode**: Current interface mode (Grid, Pattern, Menu, Help)
- **BPM**: Beats per minute for pattern playback
- **Playing**: ● (playing) or ○ (stopped)
- **Pattern**: Current pattern number
- **Pos**: Current playback position

### Visual Indicators

- **[Φ]**: Cursor position on a Phi-gate
- **Highlighted letters**: Currently active/playing codons
- **Pattern blocks**: ████ (active steps), ░░░░ (inactive steps)

## Basic Operations

### Navigation

**Grid Navigation:**
- `↑↓←→` (Arrow Keys): Move cursor through Greek grid
- `Home`: Jump to top-left corner (0,0)
- `End`: Jump to bottom-right corner (7,7)
- `Page Up/Down`: Jump by 4 rows

**Mode Switching:**
- `Tab`: Switch between Grid and Pattern views
- `Esc`: Open main menu
- `F1`: Show help screen
- `F2`: Rename current pattern
- `F6`: Save project
- `F9`: Load project

### Sound Generation

**Triggering Codons:**
- `Enter`: Play codon at cursor position
- `Space`: Start/stop pattern playback
- `R`: Start/stop recording mode
- `1-8`: Trigger specific pattern slots

**Volume and Effects:**
- `+/-`: Adjust master volume
- `Shift + +/-`: Adjust codon velocity
- `Ctrl + R`: Reset all audio parameters

### Pattern Control

**Basic Pattern Operations:**
- `Q`: Queue current codon for recording
- `W`: Write current position to pattern
- `E`: Erase current pattern step
- `D`: Delete entire pattern
- `C`: Copy current pattern
- `V`: Paste pattern

## Pattern Creation

### Recording Your First Pattern

1. **Start Recording Mode**
   ```
   Press 'R' to enter recording mode
   Status bar shows: "Recording: ●"
   ```

2. **Navigate and Trigger**
   ```
   Use arrow keys to move cursor
   Press Enter on desired Greek letters
   Each trigger is recorded with timing
   ```

3. **Stop Recording**
   ```
   Press 'R' again to stop
   Pattern is automatically saved to current slot
   ```

### Pattern Editing

**Step-by-Step Editing:**
1. Switch to Pattern view with `Tab`
2. Use arrow keys to navigate pattern steps
3. `Enter`: Toggle step on/off
4. `Delete`: Clear current step
5. `Insert`: Add new step at cursor

**Advanced Editing:**
- `Ctrl + A`: Select all steps
- `Ctrl + X`: Cut selected steps
- `Ctrl + C`: Copy selected steps
- `Ctrl + V`: Paste steps
- `Ctrl + Z`: Undo last action

### Pattern Chaining

Create complex sequences by chaining patterns:

1. **Set Chain Mode**
   ```
   Press 'M' for menu
   Select "Pattern Chain Mode"
   ```

2. **Define Chain Sequence**
   ```
   Pattern 1 → Pattern 3 → Pattern 2 → Pattern 1
   Use number keys to set chain order
   ```

3. **Play Chain**
   ```
   Press Space to play entire chain
   Each pattern plays in sequence
   ```

## Advanced Techniques

### Phi-Gate Mastery

**Understanding Phi-Gate Timing:**
- Phi-gates create temporal anchors in your patterns
- Triggering multiple Phi-gates creates harmonic resonance
- Use Phi-gates to synchronize complex polyrhythms

**Phi-Gate Combinations:**
```
Single Phi: Basic transformation
Double Phi: Harmonic doubling
Triple Phi: Golden ratio cascade
Quad Phi: Complete pattern reset
```

**Advanced Phi Techniques:**
1. **Phi Chains**: Link Phi-gates in sequence for evolving patterns
2. **Phi Clusters**: Group Phi-gates for harmonic bursts
3. **Phi Rhythms**: Use Phi timing for non-standard time signatures

### Codon Harmonics

**Creating Harmonic Relationships:**

1. **Basis + Sigma Combination**
   ```
   Ω (440Hz) + Σ (639Hz) = Perfect harmonic interval
   Creates stable, consonant sounds
   ```

2. **Phi + High Combination**
   ```
   Φ (528Hz) + Χ (741Hz) = Golden ratio harmonics
   Creates complex, evolving textures
   ```

3. **Full Spectrum Chords**
   ```
   Trigger all four classes simultaneously:
   Ω + Φ + Σ + Χ = Complete EDU chord
   ```

### Pattern Transformation

**Using EDU Logic for Pattern Evolution:**

1. **Binary Shifting**
   ```
   Original: Ω Σ Φ Χ (8,24,9,72)
   Shift Left: Σ Φ Χ Ω (24,9,72,8)
   Creates rhythmic variations
   ```

2. **Codon Inversion**
   ```
   High → Low frequency mapping
   Χ (72) becomes Ω (8)
   Creates mirror patterns
   ```

3. **Phi-Gate Modulation**
   ```
   Every Phi-gate trigger modifies subsequent codons
   Creates evolving, non-repeating sequences
   ```

### Live Performance Techniques

**Real-time Manipulation:**
- Use both hands: left for navigation, right for triggering
- Develop muscle memory for Phi-gate positions
- Practice smooth transitions between resonance classes

**Performance Patterns:**
1. **Call and Response**: Alternate between Basis and High classes
2. **Harmonic Builds**: Start with single codons, add layers
3. **Phi Drops**: Use Phi-gates for dramatic transitions
4. **Codon Solos**: Focus on single letter variations

## Troubleshooting

### Audio Issues

**No Sound Output:**
1. Check system audio settings
2. Verify ALSA/audio drivers are installed
3. EDU.TEK runs in silent mode if no audio device found
4. Visual feedback still works for learning

**Distorted Audio:**
1. Reduce master volume with `-` key
2. Lower codon velocity with `Shift + -`
3. Check for audio buffer underruns
4. Close other audio applications

**Latency Problems:**
1. Reduce audio buffer size in system settings
2. Use dedicated audio interface if available
3. Close unnecessary background applications
4. Consider real-time kernel for Linux

### Interface Issues

**Cursor Not Visible:**
1. Ensure terminal size is at least 80x24
2. Check terminal color support
3. Try different terminal emulator
4. Reset with `Ctrl + L`

**Pattern Not Recording:**
1. Verify recording mode is active (R key)
2. Check pattern slot isn't full
3. Ensure sufficient memory available
4. Try clearing pattern with D key

**Grid Display Problems:**
1. Verify Unicode support in terminal
2. Check font supports Greek characters
3. Try different terminal font
4. Use ASCII fallback mode if needed

### Performance Issues

**Slow Response:**
1. Close other applications
2. Increase terminal priority
3. Check system resource usage
4. Consider hardware limitations

**Memory Usage:**
1. Clear unused patterns
2. Restart application periodically
3. Monitor system memory
4. Reduce pattern complexity

### Getting Help

**In-Application Help:**
- `F1`: Show keyboard shortcuts
- `?`: Context-sensitive help
- `Esc → Help`: Detailed help menu

**Community Resources:**
- Check project documentation
- Report bugs via issue tracker
- Join community discussions
- Share your EDU compositions

---

*"Master the grid, understand the codons, and let the EDU-System guide your musical journey."*
