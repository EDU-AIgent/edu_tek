
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EDUCodon {
    pub name: String,
    pub value: u8,
    pub frequency: f32,
    pub is_phi_gate: bool,
    pub resonance_class: ResonanceClass,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ResonanceClass {
    Basis,      // Ω (8) - 440Hz
    Phi,        // Φ (9) - 528Hz  
    Sigma,      // Σ,Λ,Δ (24) - 639Hz
    High,       // Χ,Ψ,Θ (72) - 741Hz
}

impl EDUCodon {
    pub fn new(name: &str, value: u8, frequency: f32, is_phi_gate: bool) -> Self {
        let resonance_class = match value {
            8 => ResonanceClass::Basis,
            9 => ResonanceClass::Phi,
            24 => ResonanceClass::Sigma,
            72 => ResonanceClass::High,
            _ => ResonanceClass::Basis,
        };

        Self {
            name: name.to_string(),
            value,
            frequency,
            is_phi_gate,
            resonance_class,
        }
    }

    pub fn get_greek_letter_mappings() -> HashMap<char, EDUCodon> {
        let mut mappings = HashMap::new();
        
        // Map Greek letters to EDU codons with resonance frequencies
        mappings.insert('Ω', EDUCodon::new("OMEGA", 8, 440.0, false));
        mappings.insert('Λ', EDUCodon::new("LAMBDA", 24, 639.0, false));
        mappings.insert('Σ', EDUCodon::new("SIGMA", 24, 639.0, false));
        mappings.insert('Δ', EDUCodon::new("DELTA", 24, 639.0, false));
        mappings.insert('Φ', EDUCodon::new("PHI", 9, 528.0, true));
        mappings.insert('Χ', EDUCodon::new("CHI", 72, 741.0, false));
        mappings.insert('Ψ', EDUCodon::new("PSI", 72, 741.0, false));
        mappings.insert('Θ', EDUCodon::new("THETA", 72, 741.0, false));
        
        mappings
    }
}
