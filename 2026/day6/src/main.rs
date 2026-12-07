use crate::light_grid::LightGrid;

mod light_grid;

fn main() {
    let input = include_str!("./input").trim();

    let mut light_grid = LightGrid::new(input);

    let middle_light_id = light_grid.middle_light_id();

    println!("Part 1: {middle_light_id}");

    let light_coordinates = light_grid.get_anchored_light_coordinates(2026);

    println!("Part 2: {},{}", light_coordinates.0, light_coordinates.1);
}
