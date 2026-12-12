use rayon::iter::{IntoParallelIterator, ParallelIterator};

use crate::instruction::Instruction;

pub struct Computer {
    instructions: Vec<Instruction>,
}

impl Computer {
    pub fn new(instructions: Vec<Instruction>) -> Self {
        Self { instructions }
    }

    pub fn run(&self, initial_accumulator: isize) -> isize {
        let mut accumulator = initial_accumulator;

        for instruction in &self.instructions {
            accumulator = instruction.evaluate(accumulator);
        }

        accumulator
    }

    pub fn count_locations(&self, item_number: isize) -> usize {
        (-100_000_000_000isize..100_000_000_000isize)
            .into_par_iter()
            .filter(|&location_id| self.run(location_id) == item_number)
            .count()
    }
}
