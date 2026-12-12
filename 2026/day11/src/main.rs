use crate::{computer::Computer, instruction::Instruction};

mod computer;
mod instruction;

fn main() {
    let input = include_str!("./input").trim();

    let instructions = input.lines().map(Instruction::from).collect();
    let computer = Computer::new(instructions);

    let part_1 = computer.run(2026);
    let part_2 = computer.count_locations(2026);

    println!("Part 1: {part_1}");
    println!("Part 2: {part_2}");
}
