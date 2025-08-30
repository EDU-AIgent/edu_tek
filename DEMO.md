# EDU.TEK Demo - Minimal Viable Music Tracker

## Current Status ✅

EDU.TEK is now successfully running! The application has been built with all core features implemented:

### ✅ Implemented Features

1. **8×8 Greek Letter Grid**: Complete with cursor navigation
   - Ω, Λ, Σ, Δ, Φ, Χ, Ψ, Θ letters mapped to specific frequencies
   - Phi positions (Φ) marked with asterisks for special behavior

2. **EDU Codon System**: Fully implemented frequency mappings
   - Ω (8) → 440Hz (Basis)
   - Φ (9) → 528Hz (Phi-gate with golden ratio harmonics)
   - Σ,Λ,Δ (24) → 639Hz (Sigma class with sawtooth-like waveforms)
   - Χ,Ψ,Θ (72) → 741Hz (High class with square-ish waveforms)

3. **Audio Synthesis Engine**: Real-time sine wave generation
   - Different waveforms per resonance class
   - Phi-gate special behavior (golden ratio harmonics)
   - Graceful fallback to silent mode when no audio device available

4. **Pattern Sequencer**: 16-step pattern recording and playback
   - Real-time recording of triggered codons
   - Pattern playback with visual step indicators
   - BPM control (default 120 BPM)

5. **Terminal UI**: Clean, responsive interface
   - Grid mode for codon triggering
   - Sequencer mode for pattern editing
   - Help overlay system
   - Real-time status display

6. **Robust Error Handling**: 
   - Audio device fallback (silent mode with console output)
   - Graceful compilation and runtime behavior

## How to Use

### Controls

**Grid Mode (Default)**:
- **Arrow Keys**: Navigate the 8×8 Greek letter grid
- **Enter**: Trigger the codon at cursor position (plays sound/shows in console)
- **Space**: Play/Pause the sequencer
- **R**: Start/Stop pattern recording
- **Tab**: Switch to Sequencer mode
- **H**: Toggle help overlay
- **Q**: Quit application

**Sequencer Mode**:
- **Space**: Play/Pause sequencer
- **Enter**: Toggle current step on/off
- **Tab**: Switch back to Grid mode

### Running the Application

```bash
cd edu_tek
cargo run
```

The application will:
1. Try to initialize audio (may show warning if no audio device)
2. Display the Greek letter grid with cursor at position [0,0] (Ω)
3. Show current codon information in the right panel
4. Display status bar with mode, BPM, and recording status

### Testing the Core Features

1. **Navigate the Grid**: Use arrow keys to move around and see different Greek letters
2. **Trigger Codons**: Press Enter on different positions to hear/see different frequencies
3. **Record a Pattern**: Press 'R' to start recording, then trigger some codons with Enter
4. **Play Pattern**: Press Space to play back your recorded pattern
5. **Switch Modes**: Press Tab to see the sequencer view with step indicators

### Phi-Gate Behavior

When you trigger a Φ (Phi) position (marked with asterisks), you'll hear/see:
- More complex waveform with golden ratio harmonics (1.618)
- Special frequency of 528Hz
- Enhanced musical character compared to other codons

## Architecture Highlights

The codebase demonstrates clean Rust architecture:

- **Modular Design**: Separate modules for grid, codon, synth, sequencer, and UI
- **Real-time Audio**: Threaded audio processing with crossbeam channels
- **Error Resilience**: Graceful fallbacks and proper error handling
- **Extensible Structure**: Clear hooks for future JACK, sampling, and plugin features

## Next Steps for Extension

The current implementation provides a solid foundation for:
- JACK audio backend integration
- Sample import and playback
- MIDI controller support
- Project save/load functionality
- Advanced phi-gate behaviors
- LV2 plugin hosting

## Success Metrics ✅

- ✅ Compiles without errors
- ✅ Runs in headless environment with graceful audio fallback
- ✅ Displays Greek letter grid correctly
- ✅ Responds to keyboard input
- ✅ Shows codon information and frequency mappings
- ✅ Implements basic sequencer functionality
- ✅ Demonstrates EDU-System integration
- ✅ Follows tek's "pop-up scratchpad" philosophy

EDU.TEK successfully realizes the vision of a minimal viable desktop music tracker that integrates the EDU-System's 6-bit codon engine with an intuitive Greek letter grid interface!
