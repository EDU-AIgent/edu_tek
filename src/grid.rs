
use crate::codon::EDUCodon;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct GreekLetterGrid {
    pub grid: [[char; 8]; 8],
    pub edu_mappings: HashMap<char, EDUCodon>,
    pub phi_positions: Vec<(usize, usize)>,
    pub cursor_row: usize,
    pub cursor_col: usize,
}

impl GreekLetterGrid {
    pub fn new() -> Self {
        // 8x8 Greek letter grid from the specification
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

        let edu_mappings = EDUCodon::get_greek_letter_mappings();
        let mut phi_positions = Vec::new();

        // Find all Phi positions for special handling
        for (row, row_data) in grid.iter().enumerate() {
            for (col, &letter) in row_data.iter().enumerate() {
                if letter == 'Φ' {
                    phi_positions.push((row, col));
                }
            }
        }

        Self {
            grid,
            edu_mappings,
            phi_positions,
            cursor_row: 0,
            cursor_col: 0,
        }
    }

    pub fn get_codon_at(&self, row: usize, col: usize) -> Option<&EDUCodon> {
        if row < 8 && col < 8 {
            self.edu_mappings.get(&self.grid[row][col])
        } else {
            None
        }
    }

    pub fn get_current_codon(&self) -> Option<&EDUCodon> {
        self.get_codon_at(self.cursor_row, self.cursor_col)
    }

    pub fn is_phi_position(&self, row: usize, col: usize) -> bool {
        self.phi_positions.contains(&(row, col))
    }

    pub fn move_cursor(&mut self, direction: Direction) {
        match direction {
            Direction::Up => {
                if self.cursor_row > 0 {
                    self.cursor_row -= 1;
                }
            }
            Direction::Down => {
                if self.cursor_row < 7 {
                    self.cursor_row += 1;
                }
            }
            Direction::Left => {
                if self.cursor_col > 0 {
                    self.cursor_col -= 1;
                }
            }
            Direction::Right => {
                if self.cursor_col < 7 {
                    self.cursor_col += 1;
                }
            }
        }
    }

    pub fn get_letter_at(&self, row: usize, col: usize) -> char {
        if row < 8 && col < 8 {
            self.grid[row][col]
        } else {
            ' '
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}
