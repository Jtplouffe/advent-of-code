use std::collections::{HashSet, VecDeque};

use crate::instruction::Instruction;

pub struct Microwave<'a> {
    available_instructions: Vec<Instruction<'a>>,
}

impl<'a> Microwave<'a> {
    pub fn new(available_instructions: Vec<Instruction<'a>>) -> Self {
        Self {
            available_instructions,
        }
    }

    pub fn possible_numbers_sum(&self, max_depth: usize) -> usize {
        let mut possible_numbers = HashSet::from([0]);

        let mut queue: VecDeque<_> = self
            .available_instructions
            .iter()
            .map(|instruction| (instruction, 0, 1))
            .collect();

        let mut traversed = HashSet::new();

        while let Some((instruction, display, current_depth)) = queue.pop_front() {
            let mut next_display = instruction.apply(display);
            if next_display.to_string().len() > 4 {
                next_display = display;
            } else {
                possible_numbers.insert(next_display);
            }

            if current_depth < max_depth {
                for next_instruction in &self.available_instructions {
                    if !traversed.contains(&(next_instruction, next_display)) {
                        traversed.insert((next_instruction, next_display));
                        queue.push_back((next_instruction, next_display, current_depth + 1));
                    }
                }
            }
        }

        possible_numbers.iter().sum()
    }
}
