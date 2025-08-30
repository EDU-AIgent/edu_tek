
use crate::codon::EDUCodon;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct Pattern {
    pub steps: Vec<Step>,
    pub length: usize,
    pub current_step: usize,
    pub bpm: f32,
    pub is_playing: bool,
    pub last_step_time: Option<Instant>,
}

#[derive(Debug, Clone)]
pub struct Step {
    pub codon: Option<EDUCodon>,
    pub velocity: f32,
    pub active: bool,
}

impl Pattern {
    pub fn new(length: usize) -> Self {
        let steps = (0..length)
            .map(|_| Step {
                codon: None,
                velocity: 0.8,
                active: false,
            })
            .collect();

        Self {
            steps,
            length,
            current_step: 0,
            bpm: 120.0,
            is_playing: false,
            last_step_time: None,
        }
    }

    pub fn set_step(&mut self, step: usize, codon: Option<EDUCodon>, velocity: f32) {
        if step < self.length {
            let active = codon.is_some();
            self.steps[step] = Step {
                codon,
                velocity,
                active,
            };
        }
    }

    pub fn toggle_step(&mut self, step: usize) {
        if step < self.length {
            self.steps[step].active = !self.steps[step].active;
        }
    }

    pub fn play(&mut self) {
        self.is_playing = true;
        self.last_step_time = Some(Instant::now());
    }

    pub fn stop(&mut self) {
        self.is_playing = false;
        self.current_step = 0;
    }

    pub fn pause(&mut self) {
        self.is_playing = false;
    }

    pub fn update(&mut self) -> Option<&Step> {
        if !self.is_playing {
            return None;
        }

        let now = Instant::now();
        let step_duration = Duration::from_millis((60000.0 / (self.bpm * 4.0)) as u64);

        if let Some(last_time) = self.last_step_time {
            if now.duration_since(last_time) >= step_duration {
                let current_step = &self.steps[self.current_step];
                
                self.current_step = (self.current_step + 1) % self.length;
                self.last_step_time = Some(now);

                if current_step.active {
                    return Some(current_step);
                }
            }
        }

        None
    }

    pub fn get_current_step(&self) -> usize {
        self.current_step
    }
}

pub struct Sequencer {
    pub patterns: Vec<Pattern>,
    pub current_pattern: usize,
    pub recording: bool,
    pub record_step: usize,
}

impl Sequencer {
    pub fn new() -> Self {
        let mut patterns = Vec::new();
        patterns.push(Pattern::new(16)); // Default 16-step pattern

        Self {
            patterns,
            current_pattern: 0,
            recording: false,
            record_step: 0,
        }
    }

    pub fn get_current_pattern_mut(&mut self) -> &mut Pattern {
        &mut self.patterns[self.current_pattern]
    }

    pub fn get_current_pattern(&self) -> &Pattern {
        &self.patterns[self.current_pattern]
    }

    pub fn start_recording(&mut self) {
        self.recording = true;
        self.record_step = 0;
    }

    pub fn stop_recording(&mut self) {
        self.recording = false;
    }

    pub fn record_codon(&mut self, codon: EDUCodon, velocity: f32) {
        if self.recording {
            let record_step = self.record_step;
            let pattern_length = self.get_current_pattern().length;
            if record_step < pattern_length {
                self.get_current_pattern_mut().set_step(record_step, Some(codon), velocity);
                self.record_step += 1;
            }
        }
    }

    pub fn update(&mut self) -> Option<&Step> {
        self.get_current_pattern_mut().update()
    }
}
