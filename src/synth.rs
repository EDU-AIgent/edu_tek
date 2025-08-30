
use crate::codon::{EDUCodon, ResonanceClass};
use crossbeam::channel::{Receiver, Sender};
use rodio::{OutputStream, Sink, Source};
use std::f32::consts::PI;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

pub struct AudioEngine {
    command_sender: Sender<AudioCommand>,
    _stream: Option<OutputStream>,
    sink: Option<Arc<Mutex<Sink>>>,
    silent_mode: bool,
}

#[derive(Debug, Clone)]
pub enum AudioCommand {
    TriggerCodon(EDUCodon, f32), // codon, velocity
    StopAll,
    SetVolume(f32),
}

impl AudioEngine {
    pub fn new() -> anyhow::Result<Self> {
        let (command_sender, command_receiver) = crossbeam::channel::unbounded();
        
        // Try to initialize audio, but don't fail if no device is available
        match OutputStream::try_default() {
            Ok((_stream, stream_handle)) => {
                match Sink::try_new(&stream_handle) {
                    Ok(sink) => {
                        let sink = Arc::new(Mutex::new(sink));
                        
                        // Start audio processing thread
                        let sink_clone = Arc::clone(&sink);
                        thread::spawn(move || {
                            Self::audio_thread(command_receiver, Some(sink_clone));
                        });

                        Ok(Self {
                            command_sender,
                            _stream: Some(_stream),
                            sink: Some(sink),
                            silent_mode: false,
                        })
                    }
                    Err(_) => {
                        eprintln!("Warning: Failed to create audio sink. Running in silent mode.");
                        Self::create_silent_engine(command_sender, command_receiver)
                    }
                }
            }
            Err(_) => {
                eprintln!("Warning: No audio device available. Running in silent mode.");
                Self::create_silent_engine(command_sender, command_receiver)
            }
        }
    }

    fn create_silent_engine(
        command_sender: Sender<AudioCommand>,
        command_receiver: Receiver<AudioCommand>,
    ) -> anyhow::Result<Self> {
        // Start a dummy audio thread that just consumes commands
        thread::spawn(move || {
            Self::audio_thread(command_receiver, None);
        });

        Ok(Self {
            command_sender,
            _stream: None,
            sink: None,
            silent_mode: true,
        })
    }

    pub fn new_silent() -> Self {
        let (command_sender, command_receiver) = crossbeam::channel::unbounded();
        
        // Start a dummy audio thread that just consumes commands
        thread::spawn(move || {
            Self::audio_thread(command_receiver, None);
        });

        Self {
            command_sender,
            _stream: None,
            sink: None,
            silent_mode: true,
        }
    }

    pub fn trigger_codon(&self, codon: &EDUCodon, velocity: f32) {
        let _ = self.command_sender.send(AudioCommand::TriggerCodon(codon.clone(), velocity));
    }

    pub fn stop_all(&self) {
        let _ = self.command_sender.send(AudioCommand::StopAll);
    }

    fn audio_thread(receiver: Receiver<AudioCommand>, sink: Option<Arc<Mutex<Sink>>>) {
        while let Ok(command) = receiver.recv() {
            match command {
                AudioCommand::TriggerCodon(codon, velocity) => {
                    if let Some(ref sink) = sink {
                        if let Ok(sink) = sink.lock() {
                            let source = EDUOscillator::new(codon, velocity);
                            sink.append(source);
                        }
                    } else {
                        // Silent mode: just print what would be played
                        println!("♪ {} ({:.1} Hz) @ {:.1}", codon.name, codon.frequency, velocity);
                    }
                }
                AudioCommand::StopAll => {
                    if let Some(ref sink) = sink {
                        if let Ok(sink) = sink.lock() {
                            sink.stop();
                        }
                    }
                }
                AudioCommand::SetVolume(volume) => {
                    if let Some(ref sink) = sink {
                        if let Ok(sink) = sink.lock() {
                            sink.set_volume(volume);
                        }
                    }
                }
            }
        }
    }
}

struct EDUOscillator {
    codon: EDUCodon,
    phase: f32,
    sample_rate: u32,
    duration: Duration,
    elapsed: Duration,
    velocity: f32,
}

impl EDUOscillator {
    fn new(codon: EDUCodon, velocity: f32) -> Self {
        Self {
            codon,
            phase: 0.0,
            sample_rate: 44100,
            duration: Duration::from_millis(500), // 500ms note duration
            elapsed: Duration::ZERO,
            velocity,
        }
    }

    fn generate_sample(&mut self) -> f32 {
        let t = self.phase * 2.0 * PI;
        
        // Generate different waveforms based on resonance class
        let raw_sample = match self.codon.resonance_class {
            ResonanceClass::Basis => t.sin(), // Pure sine for Omega
            ResonanceClass::Phi => {
                // More complex waveform for phi-gates with golden ratio harmonics
                t.sin() + 0.3 * (t * 1.618).sin()
            },
            ResonanceClass::Sigma => {
                // Sawtooth-like for sigma class
                t.sin() + 0.5 * (t * 2.0).sin() / 2.0
            },
            ResonanceClass::High => {
                // Square-ish for high frequency class
                if t.sin() > 0.0 { 0.7 } else { -0.7 }
            }
        };

        // Apply envelope (simple exponential decay)
        let envelope = (-self.elapsed.as_secs_f32() * 2.0).exp();
        
        // Advance phase
        self.phase += self.codon.frequency / self.sample_rate as f32;
        if self.phase > 1.0 {
            self.phase -= 1.0;
        }

        raw_sample * envelope * self.velocity * 0.3
    }
}

impl Source for EDUOscillator {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> u16 {
        1
    }

    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn total_duration(&self) -> Option<Duration> {
        Some(self.duration)
    }
}

impl Iterator for EDUOscillator {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.elapsed >= self.duration {
            return None;
        }

        let sample = self.generate_sample();
        self.elapsed += Duration::from_nanos(1_000_000_000 / self.sample_rate as u64);
        
        Some(sample)
    }
}
