use crate::map::Map;

mod map;
mod vector2;

fn main() {
    let input = include_str!("./input").trim();

    let maps: Vec<_> = input.split("\n\n").map(Map::from).collect();

    let part_1: usize = maps
        .iter()
        .map(|map| map.minimum_individual_instructions_sum())
        .product();

    let part_2: usize = maps
        .iter()
        .map(|map| map.minimum_broadcast_instructions())
        .product();

    println!("Part 1: {part_1}");
    println!("Part 2: {part_2}");
}
