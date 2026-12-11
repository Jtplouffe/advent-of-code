use std::collections::{HashMap, HashSet, VecDeque};

use crate::vector2::Vector2;

const DIRECTIONS: &[Vector2] = &[
    Vector2::new(-1, 0),
    Vector2::new(0, -1),
    Vector2::new(1, 0),
    Vector2::new(0, 1),
];

pub struct Map {
    paths: HashSet<Vector2>,
    shelters: HashSet<Vector2>,
    robot_starting_positions: Vec<Vector2>,
    size: Vector2,
}

impl Map {
    pub fn minimum_individual_instructions_sum(&self) -> usize {
        self.robot_starting_positions
            .iter()
            .map(|starting_position| self.minimum_robot_instruction_count(starting_position))
            .sum()
    }

    pub fn minimum_broadcast_instructions(&self) -> usize {
        let computed_next_positions: HashMap<usize, Vec<usize>> = self
            .paths
            .iter()
            .map(|position| {
                let next_positions = DIRECTIONS
                    .iter()
                    .map(|direction| {
                        let next_position = position.add(direction);
                        if self.paths.contains(&next_position) {
                            next_position.index(&self.size)
                        } else {
                            position.index(&self.size)
                        }
                    })
                    .collect();

                (position.index(&self.size), next_positions)
            })
            .collect();

        let computed_shelters: HashSet<_> = self
            .shelters
            .iter()
            .map(|position| position.index(&self.size))
            .collect();

        let mut queue = VecDeque::new();

        let mut starting_positions: Vec<_> = self
            .robot_starting_positions
            .iter()
            .map(|position| position.index(&self.size))
            .collect();
        starting_positions.sort_unstable();

        let mut visited = HashSet::new();
        visited.insert(starting_positions.clone());

        queue.push_back((starting_positions, 0));

        while let Some((positions, instruction_count)) = queue.pop_front() {
            let are_all_sheltered = positions
                .iter()
                .all(|position| computed_shelters.contains(position));
            if are_all_sheltered {
                return instruction_count;
            }

            for (index, _) in DIRECTIONS.iter().enumerate() {
                let mut next_positions: Vec<_> = positions
                    .iter()
                    .map(|position| computed_next_positions.get(position).unwrap()[index])
                    .collect();

                next_positions.sort_unstable();

                if next_positions != positions && visited.insert(next_positions.clone()) {
                    queue.push_back((next_positions, instruction_count + 1));
                }
            }
        }

        unreachable!("No solution");
    }

    fn minimum_robot_instruction_count(&self, starting_position: &Vector2) -> usize {
        let mut queue = VecDeque::new();
        queue.push_back((*starting_position, HashSet::new()));

        let mut shortest_path_length: Option<usize> = None;

        while let Some((position, path)) = queue.pop_front() {
            if let Some(shortest_path) = &shortest_path_length
                && *shortest_path < path.len()
            {
                // No point in continuing down this path if maze was already solved with lower instruction count
                continue;
            }

            if self.shelters.contains(&position) {
                if shortest_path_length
                    .is_none_or(|shortest_path_length| shortest_path_length > path.len())
                {
                    shortest_path_length = Some(path.len());
                }

                continue;
            }

            for direction in DIRECTIONS {
                let next_position = position.add(direction);
                if !self.paths.contains(&next_position) || path.contains(&next_position) {
                    continue;
                }

                let mut next_path = path.clone();
                next_path.insert(next_position);
                queue.push_back((next_position, next_path));
            }
        }

        shortest_path_length.expect("Could not find minimum number of instruction")
    }
}

impl From<&str> for Map {
    fn from(value: &str) -> Self {
        let mut paths = HashSet::new();
        let mut shelters = HashSet::new();
        let mut crystals = HashSet::new();
        let mut robot_starting_positions = Vec::new();

        let mut max_y = 0;
        let mut max_x = 0;

        for (y, line) in value.lines().enumerate() {
            let y = y as isize;
            max_y = y;

            for (x, char) in line.chars().enumerate() {
                let x = x as isize;
                if x > max_x {
                    max_x = x;
                }

                match char {
                    '#' => {
                        crystals.insert(Vector2::new(x, y));
                    }
                    'S' => {
                        paths.insert(Vector2::new(x, y));
                        shelters.insert(Vector2::new(x, y));
                    }
                    '.' => {
                        paths.insert(Vector2::new(x, y));
                    }
                    '@' => {
                        paths.insert(Vector2::new(x, y));
                        robot_starting_positions.push(Vector2::new(x, y));
                    }
                    _ => {}
                }
            }
        }

        Self {
            paths,
            shelters,
            robot_starting_positions,
            size: Vector2::new(max_x + 1, max_y + 1),
        }
    }
}
