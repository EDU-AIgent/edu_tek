# EDU.TEK Examples and Tutorials

## Table of Contents
1. [Getting Started](#getting-started)
2. [Basic Codon Exploration](#basic-codon-exploration)
3. [Phi-Gate Mastery](#phi-gate-mastery)
4. [Pattern Creation Tutorials](#pattern-creation-tutorials)
5. [Advanced Techniques](#advanced-techniques)
6. [Musical Compositions](#musical-compositions)
7. [EDU-System Experiments](#edu-system-experiments)
8. [Troubleshooting Common Issues](#troubleshooting-common-issues)

## Getting Started

### Your First Session

Let's start with a simple exploration of the Greek grid:

1. **Launch EDU.TEK**
   ```bash
   cd edu_tek
   cargo run
   ```

2. **Navigate the Grid**
   ```
   Use arrow keys to move the cursor around
   Notice the different Greek letters: Ω, Λ, Σ, Δ, Φ, Χ, Ψ, Θ
   ```

3. **Trigger Your First Codon**
   ```
   Move cursor to position (0,0) - the Ω (Omega)
   Press Enter to hear the 440Hz foundation tone
   ```

4. **Explore Different Letters**
   ```
   Move to (2,1) - the Φ (Phi) - press Enter
   Notice the different sound quality at 528Hz
   Move to (0,4) - the Χ (Chi) - press Enter
   Hear the higher frequency at 741Hz
   ```

### Understanding the Visual Feedback

```
Current Grid View:
┌─────────────────┐
│ Ω Λ Σ Λ Χ Χ Χ Ψ │
│ Ω Ψ Χ Λ Δ Δ Λ Ω │
│ Χ[Φ]Δ Ψ Ω Δ Ψ Ψ │  ← Cursor on Phi-gate
│ Δ Σ Δ Δ Δ Φ Θ Λ │
│ Φ Χ Λ Φ Σ Σ Σ Σ │
│ Σ Χ Θ Θ Σ Θ Φ Χ │
│ Ω Ψ Ω Λ Δ Δ Ω Ω │
│ Σ Ω Δ Φ Θ Λ Φ Φ │
└─────────────────┘

Status: Mode: Grid | BPM: 120 | Playing: ○ | Pattern: 1 | Pos: 0
```

**Visual Elements**:
- `[Φ]`: Cursor position (brackets around current letter)
- Φ in magenta: Phi-gate positions (special behavior)
- Regular letters in white: Standard codons
- Status bar shows current mode and playback state

## Basic Codon Exploration

### Exercise 1: Frequency Relationships

Explore the four resonance classes by triggering codons in sequence:

```
Session: Resonance Class Exploration
1. Move to (0,0) - Ω - Press Enter (440Hz - Basis)
2. Move to (2,1) - Φ - Press Enter (528Hz - Phi)
3. Move to (0,1) - Λ - Press Enter (639Hz - Sigma)
4. Move to (0,4) - Χ - Press Enter (741Hz - High)

Listen for:
- Ω: Pure, stable sine wave
- Φ: Complex harmonic with golden ratio overtones
- Λ: Sawtooth-like with bright harmonics
- Χ: Square-ish, percussive character
```

### Exercise 2: Harmonic Intervals

Create harmonic relationships by triggering multiple codons:

```
Session: Building Harmonic Intervals
1. Trigger Ω (440Hz) - foundation
2. Quickly trigger Φ (528Hz) - creates interval
3. Add Λ (639Hz) - builds triad
4. Complete with Χ (741Hz) - full EDU chord

Result: Four-note chord based on EDU-System frequencies
Mathematical relationship: 440:528:639:741 Hz
```

### Exercise 3: Waveform Characteristics

Compare waveform types across resonance classes:

```
Basis Class (Ω - 8):
- Pure sine wave
- Stable, foundational
- No harmonics
- Use for: Bass lines, drones

Phi Class (Φ - 9):
- Complex waveform: sin(t) + 0.3 * sin(t * 1.618)
- Golden ratio harmonics
- Transformative character
- Use for: Transitions, special effects

Sigma Class (Σ,Λ,Δ - 24):
- Sawtooth-like: sin(t) + 0.5 * sin(t * 2) / 2
- Bright harmonics
- Mid-range presence
- Use for: Melodies, leads

High Class (Χ,Ψ,Θ - 72):
- Square-ish: if sin(t) > 0 then 0.7 else -0.7
- Sharp, percussive
- Upper frequency range
- Use for: Percussion, accents
```

## Phi-Gate Mastery

### Understanding Phi-Gate Positions

The grid contains 8 Phi-gates at specific positions:

```
Phi-Gate Map:
Row 2, Col 1: (2,1) - Primary transformation gate
Row 3, Col 5: (3,5) - Harmonic resonance point
Row 4, Col 0: (4,0) - Pattern reset trigger
Row 4, Col 3: (4,3) - Golden ratio modulation
Row 5, Col 6: (5,6) - Frequency cascade
Row 7, Col 3: (7,3) - Sequence termination
Row 7, Col 6: (7,6) - Dual phi-gate
Row 7, Col 7: (7,7) - Master phi-gate
```

### Exercise 4: Single Phi-Gate Effects

```
Session: Phi-Gate Behavior Study
1. Trigger several regular codons (Ω, Λ, Σ)
2. Move to (2,1) - Primary Phi-gate
3. Press Enter - observe the transformation:
   - All active oscillators reset phase to 0
   - Amplitude scaling by golden ratio (1.618)
   - Harmonic filtering effects
   - Pattern modifications

Expected Result: Dramatic change in the sonic texture
```

### Exercise 5: Phi-Gate Combinations

```
Session: Multiple Phi-Gate Triggers
1. Start with foundation: Trigger Ω at (0,0)
2. Add harmony: Trigger Σ at (0,2)
3. First Phi-gate: (2,1) - Phase reset
4. Second Phi-gate: (4,3) - Golden ratio boost
5. Third Phi-gate: (7,7) - Master transformation

Observe: Each Phi-gate adds cumulative effects
- Counter increments: 1, 2, 3
- Different behaviors based on counter % 4
- Increasingly complex transformations
```

### Exercise 6: Phi-Gate Timing Patterns

```
Session: Rhythmic Phi-Gate Usage
Create a rhythmic pattern using Phi-gates:

Beat 1: Ω (foundation)
Beat 2: Φ (phi-gate) - transformation
Beat 3: Λ (melody)
Beat 4: Φ (phi-gate) - reset

Repeat this pattern to hear how Phi-gates create
rhythmic punctuation and harmonic evolution.
```

## Pattern Creation Tutorials

### Tutorial 1: Recording Your First Pattern

```
Session: Basic Pattern Recording
1. Press 'R' to start recording
   Status shows: "Recording: ●"

2. Create a simple 4-step pattern:
   Step 1: Move to (0,0) Ω - Press Enter
   Step 2: Move to (0,2) Σ - Press Enter  
   Step 3: Move to (2,1) Φ - Press Enter (Phi-gate!)
   Step 4: Move to (0,0) Ω - Press Enter

3. Press 'R' to stop recording
   Pattern is saved to Pattern 1

4. Press Space to play back your pattern
   Listen to the recorded sequence with timing
```

### Tutorial 2: Pattern Editing

```
Session: Editing Recorded Patterns
1. Press Tab to switch to Pattern View
2. Use arrow keys to navigate pattern steps
3. Press Enter to toggle steps on/off
4. Press Delete to clear individual steps
5. Press Insert to add new steps

Pattern View Display:
████░░░░████░░░░
Step: 1  2  3  4  5  6  7  8
      Ω  -  Φ  -  Ω  -  -  -

Legend: ████ = active step, ░░░░ = empty step
```

### Tutorial 3: Multi-Pattern Composition

```
Session: Creating Pattern Chains
1. Record Pattern 1: Ω-Σ-Φ-Ω (foundation rhythm)
2. Record Pattern 2: Λ-Δ-Ψ-Θ (melody line)
3. Record Pattern 3: Φ-Φ-Χ-Ω (phi-gate special)

4. Chain patterns together:
   Press 'M' for menu
   Select "Pattern Chain Mode"
   Set sequence: 1→2→3→1

5. Press Space to play the full chain
   Each pattern plays in sequence automatically
```

### Tutorial 4: Advanced Pattern Techniques

```
Session: Complex Pattern Creation
Create a polyrhythmic pattern using different time signatures:

Pattern A (4/4): Ω-Σ-Φ-Λ
Pattern B (3/4): Δ-Ψ-Θ
Pattern C (5/4): Χ-Φ-Ω-Σ-Λ

When played simultaneously, these create complex
polyrhythmic relationships that align every 60 steps
(LCM of 4, 3, and 5 = 60).
```

## Advanced Techniques

### Technique 1: Codon Harmonics

```
Session: Building Complex Harmonies
Create rich harmonic textures by layering codons:

Foundation Layer:
- Ω (440Hz) - Root
- Ω (440Hz) - Octave doubling

Harmonic Layer:
- Φ (528Hz) - Golden ratio interval
- Λ (639Hz) - Perfect fifth equivalent

Texture Layer:
- Χ (741Hz) - Upper harmonic
- Ψ (741Hz) - Harmonic doubling

Result: Six-voice EDU harmony with mathematical
relationships based on the codon frequency ratios.
```

### Technique 2: Binary Pattern Transformation

```
Session: EDU-System Binary Manipulation
Use the 6-bit codon system for pattern transformation:

Original Pattern: Ω-Λ-Σ-Φ (8,24,24,9)
Binary: 001000-011000-011000-001001

Transformation 1 - Bit Shift Left:
010000-110000-110000-010010 (16,48,48,18)
Result: Higher frequency versions

Transformation 2 - Bit Inversion:
110111-100111-100111-110110 (55,39,39,54)
Result: Completely different codon set

This demonstrates how EDU-System mathematics
can generate new musical material.
```

### Technique 3: Phi-Gate Modulation

```
Session: Advanced Phi-Gate Usage
Create evolving textures using Phi-gate modulation:

1. Establish base pattern: Ω-Σ-Λ-Δ
2. Add Phi-gate at beat 3: Ω-Σ-Φ-Δ
3. Each loop, the Phi-gate modifies the pattern:
   
   Loop 1: Ω-Σ-Φ-Δ (original)
   Loop 2: Ω-Σ-Φ-Δ (phase reset)
   Loop 3: Ω-Σ-Φ-Δ (amplitude boost)
   Loop 4: Ω-Σ-Φ-Δ (filter sweep)
   
4. Pattern evolves continuously due to Phi-gate counter
```

### Technique 4: Resonance Class Composition

```
Session: Structured Composition by Class
Organize your composition by resonance classes:

Section A - Basis Foundation (8):
- Use only Ω codons
- Create rhythmic foundation
- Establish tonal center

Section B - Sigma Development (24):
- Introduce Σ, Λ, Δ codons
- Build melodic content
- Develop harmonic movement

Section C - High Energy (72):
- Add Χ, Ψ, Θ codons
- Create rhythmic complexity
- Build to climax

Section D - Phi Transformation (9):
- Strategic Φ placement
- Transform previous material
- Create resolution

This structure follows EDU-System logic while
creating musically satisfying compositions.
```

## Musical Compositions

### Composition 1: "Omega Drone"

```
Minimalist piece exploring the foundation frequency:

Pattern 1 (16 beats):
Ω - - - Ω - - - Ω - - - Ω - - -

Pattern 2 (16 beats):
- Ω - - - Ω - - - Ω - - - Ω - -

Pattern 3 (8 beats):
Ω - Ω - Ω - Ω -

Instructions:
1. Record each pattern separately
2. Layer them for polyrhythmic effect
3. Let run for 5+ minutes
4. Add occasional Φ for transformation

Result: Meditative drone with subtle rhythmic
complexity based on mathematical relationships.
```

### Composition 2: "Phi-Gate Cascade"

```
Dynamic piece showcasing Phi-gate transformations:

Intro (32 beats):
Ω-Σ-Λ-Δ (establish foundation)

Development (64 beats):
Ω-Σ-Φ-Δ (add first Phi-gate)
Ω-Φ-Λ-Φ (increase Phi density)
Φ-Σ-Φ-Δ (Phi dominance)

Climax (32 beats):
Φ-Φ-Φ-Φ (maximum transformation)

Resolution (32 beats):
Ω-Σ-Λ-Ω (return to foundation)

Each Phi-gate creates cumulative transformations,
building intensity through mathematical progression.
```

### Composition 3: "Binary Fugue"

```
Contrapuntal piece using binary transformations:

Subject: Ω-Λ-Σ-Φ (8,24,24,9)
Binary: 001000-011000-011000-001001

Answer (bit shift): 010000-110000-110000-010010
Codons: (16,48,48,18) - higher frequency versions

Counter-subject (inversion): 110111-100111-100111-110110
Codons: (55,39,39,54) - complementary frequencies

Development:
- Combine all three voices
- Add Phi-gates at structural points
- Create stretto using overlapping entries

Result: Complex polyphonic texture based on
EDU-System mathematical relationships.
```

## EDU-System Experiments

### Experiment 1: Frequency Ratio Analysis

```
Session: Mathematical Frequency Relationships
Analyze the harmonic relationships in EDU frequencies:

Basis: 440Hz (Ω)
Phi: 528Hz (Φ) - Ratio: 528/440 = 1.2
Sigma: 639Hz (Σ,Λ,Δ) - Ratio: 639/440 = 1.452
High: 741Hz (Χ,Ψ,Θ) - Ratio: 741/440 = 1.684

Observations:
- Phi ratio (1.2) creates unique harmonic interval
- Sigma ratio (1.452) approximates tritone
- High ratio (1.684) close to golden ratio (1.618)

Experiment: Create scales using these ratios
Base × 1.0 = 440Hz
Base × 1.2 = 528Hz  
Base × 1.452 = 639Hz
Base × 1.684 = 741Hz
```

### Experiment 2: Golden Ratio Exploration

```
Session: Phi-Gate Mathematical Behavior
Study how golden ratio affects audio parameters:

Setup:
1. Trigger Ω (440Hz) - establish baseline
2. Trigger Φ - observe transformations

Phi-Gate Effects (counter % 4):
Counter 1: Phase reset (synchronization)
Counter 2: Amplitude × 1.618 (golden boost)
Counter 3: Frequency ÷ 1.618 (golden cut)
Counter 4: Time × 1.618 (temporal stretch)

Mathematical Analysis:
- 440Hz × 1.618 = 712Hz (amplitude boost)
- 440Hz ÷ 1.618 = 272Hz (frequency cut)
- Creates harmonic series based on φ
```

### Experiment 3: 6-Bit Codon Generation

```
Session: Binary Sequence to Music
Convert arbitrary data to EDU codons:

Example: Convert text "HELLO" to music
H = 72 (01001000) → 6-bit: 001000 → 8 → Ω
E = 69 (01000101) → 6-bit: 000101 → 5 → Custom
L = 76 (01001100) → 6-bit: 001100 → 12 → Custom  
L = 76 (01001100) → 6-bit: 001100 → 12 → Custom
O = 79 (01001111) → 6-bit: 001111 → 15 → Custom

Result: Text becomes musical sequence
Demonstrates EDU-System data-to-music conversion
```

### Experiment 4: Resonance Class Mixing

```
Session: Cross-Class Harmonic Analysis
Study interactions between different resonance classes:

Test 1: Basis + Phi
Ω (440Hz) + Φ (528Hz) = Consonant interval
Mathematical ratio: 528/440 = 1.2 (major third-ish)

Test 2: Sigma + High  
Σ (639Hz) + Χ (741Hz) = Dissonant interval
Mathematical ratio: 741/639 = 1.16 (minor second-ish)

Test 3: All Classes
Ω + Φ + Σ + Χ = Complex chord
Ratios: 1:1.2:1.452:1.684
Creates unique EDU-System harmony
```

## Troubleshooting Common Issues

### Issue 1: No Audio Output

```
Problem: Pressing Enter on codons produces no sound

Diagnosis:
1. Check status bar for "Audio: Silent Mode"
2. Verify system audio is working
3. Check ALSA/audio drivers

Solution:
1. Test system audio: `speaker-test -c 2`
2. Install audio libraries: `sudo apt install libasound2-dev`
3. Restart EDU.TEK
4. If still silent, visual feedback still works for learning

Workaround:
- Use visual patterns to learn interface
- Practice navigation and pattern creation
- Audio will work once drivers are resolved
```

### Issue 2: Cursor Not Visible

```
Problem: Can't see cursor position in grid

Diagnosis:
1. Terminal too small (need 80x24 minimum)
2. Unicode/Greek character support missing
3. Color support disabled

Solution:
1. Resize terminal: `resize -s 30 90`
2. Check font supports Greek: Ω Λ Σ Δ Φ Χ Ψ Θ
3. Enable color: `export TERM=xterm-256color`

Workaround:
- Use arrow keys to navigate by counting
- Status bar shows current mode
- Pattern view shows position numerically
```

### Issue 3: Pattern Not Recording

```
Problem: Pressing 'R' doesn't start recording

Diagnosis:
1. Already in recording mode
2. Pattern memory full
3. Sequencer not initialized

Solution:
1. Check status bar for "Recording: ●"
2. Press 'R' again to stop, then restart
3. Clear pattern with 'D' key
4. Restart application if needed

Verification:
- Status bar shows recording state
- Pattern view updates with new steps
- Playback works after recording
```

### Issue 4: Phi-Gates Not Working

```
Problem: Phi-gates don't seem to have special effects

Diagnosis:
1. No other oscillators active
2. Audio in silent mode
3. Phi-gate counter not incrementing

Solution:
1. Trigger regular codons first (Ω, Σ, Λ)
2. Then trigger Phi-gate (Φ) to hear difference
3. Enable audio output if in silent mode

Expected Behavior:
- Phase synchronization of active sounds
- Amplitude changes (golden ratio scaling)
- Harmonic filtering effects
- Counter increments with each Phi trigger
```

### Issue 5: Performance Problems

```
Problem: Slow response, audio dropouts

Diagnosis:
1. High CPU usage
2. Audio buffer underruns
3. Terminal rendering issues

Solution:
1. Close other applications
2. Increase audio buffer size in system
3. Use smaller terminal window
4. Reduce pattern complexity

Optimization:
- Run in release mode: `cargo run --release`
- Use dedicated audio interface
- Consider real-time kernel (Linux)
```

### Issue 6: Grid Layout Confusion

```
Problem: Can't find specific Greek letters

Reference Grid:
Row 0: Ω Λ Σ Λ Χ Χ Χ Ψ
Row 1: Ω Ψ Χ Λ Δ Δ Λ Ω  
Row 2: Χ Φ Δ Ψ Ω Δ Ψ Ψ
Row 3: Δ Σ Δ Δ Δ Φ Θ Λ
Row 4: Φ Χ Λ Φ Σ Σ Σ Σ
Row 5: Σ Χ Θ Θ Σ Θ Φ Χ
Row 6: Ω Ψ Ω Λ Δ Δ Ω Ω
Row 7: Σ Ω Δ Φ Θ Λ Φ Φ

Phi-Gate Positions:
(2,1), (3,5), (4,0), (4,3), (5,6), (7,3), (7,6), (7,7)

Navigation Tips:
- Home key: Jump to (0,0)
- End key: Jump to (7,7)  
- Count rows/columns from top-left
- Phi-gates appear in magenta color
```

---

These examples provide a comprehensive foundation for exploring EDU.TEK's unique codon-to-music system. Start with the basic exercises and gradually work up to the advanced compositions as you become familiar with the EDU-System concepts.

*"Every codon tells a story, every pattern reveals truth, every Phi-gate opens new possibilities."*
