use std::collections::HashMap;

const COLORS: &[char] = &['r', 'o', 'y', 'g', 'b', 'v'];
const STARTING_COLOR: char = COLORS[0];

fn main() {
    let input = include_str!("./input").trim();

    let program: Vec<_> = input.chars().collect();

    let part1 = total_traveled_distance(&program);
    let longest_program = make_longest_program(&program);
    let part2 = total_traveled_distance(&longest_program);

    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}

fn total_traveled_distance(program: &[char]) -> usize {
    let color_index_map: HashMap<_, _> = COLORS
        .iter()
        .enumerate()
        .map(|(index, color)| (color, index))
        .collect();

    [STARTING_COLOR]
        .iter()
        .chain(program.iter())
        .zip(program.iter())
        .map(|(left, right)| {
            if left == right {
                return COLORS.len();
            }

            let left_index = color_index_map.get(left).unwrap();
            let right_index = color_index_map.get(right).unwrap();

            ((right_index + COLORS.len()) - left_index) % COLORS.len()
        })
        .sum()
}

fn make_longest_program(program: &[char]) -> Vec<char> {
    let mut program: Vec<_> = program.iter().collect();

    let color_index_map: HashMap<_, _> = COLORS
        .iter()
        .enumerate()
        .map(|(index, color)| (color, index))
        .collect();

    let mut current_color = STARTING_COLOR;

    let mut longest_program = Vec::new();

    while !program.is_empty() {
        // Count remaining current color in program, and multiply by total amount of uniq colors
        let remaining_current_color = program
            .iter()
            .filter(|&&&color| color == current_color)
            .count();

        if remaining_current_color >= 1 {
            // The longest distance between two colors in the same color, so it's equal to the number of colors in the sequence
            longest_program.extend(vec![current_color; remaining_current_color]);
        }

        program.retain(|&&color| color != current_color);

        // From the current color (now without any duplicate of current color), find the next best color to go to
        let current_color_index = color_index_map
            .get(&current_color)
            .expect("invalid current color");
        for color_index_offset in (1..=6).rev() {
            let potential_next_color_index =
                (current_color_index + color_index_offset) % COLORS.len();
            let potential_next_color = COLORS[potential_next_color_index];

            if program.contains(&&potential_next_color) {
                current_color = potential_next_color;
                longest_program.push(current_color);
                program.remove(0);
                break;
            }
        }
    }

    longest_program
}
