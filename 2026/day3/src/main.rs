use crate::forest::Forest;

mod forest;

fn main() {
    let input = include_str!("./input");

    let forest = Forest::new(input);

    let part_1 = forest.strict_grid_aligned_square_count();
    let part_2 = forest.loose_grid_aligned_square_count();

    println!("Part 1: {part_1}");
    println!("Part 2: {part_2}");
}
