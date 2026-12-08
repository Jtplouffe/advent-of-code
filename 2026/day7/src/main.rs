use crate::{instruction::Instruction, map::Map};

mod instruction;
mod map;
mod vector_2;

fn main() {
    let input = include_str!("./input").trim();

    let instructions = input.lines().map(Instruction::new).collect();
    let map = Map::new(instructions);

    let shovel_position = map.find_position("SHOVEL");

    println!("Part 1: {},{}", shovel_position.x, shovel_position.y);

    // I ain't doing z3
}
