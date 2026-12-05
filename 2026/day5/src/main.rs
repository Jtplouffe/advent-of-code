use crate::{instruction::Instruction, microwave::Microwave};

mod instruction;
mod microwave;

fn main() {
    let input = include_str!("./input");

    let instructions = input.split_whitespace().map(Instruction::new).collect();
    let microwave = Microwave::new(instructions);

    let part_1 = microwave.possible_numbers_sum(3);
    // 100 depth should be plenty enough
    let part_2 = microwave.possible_numbers_sum(100);

    println!("Part 1: {part_1}");
    println!("Part 2: {part_2}");
}
