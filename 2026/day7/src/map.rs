use std::collections::HashMap;

use crate::{
    instruction::{BetweenLocation, Instruction, RelativeLocation},
    vector_2::Vector2,
};

pub struct Map<'a> {
    instructions: Vec<Instruction<'a>>,
}

impl<'a> Map<'a> {
    pub fn new(instructions: Vec<Instruction<'a>>) -> Self {
        Self { instructions }
    }

    pub fn find_position(&self, location: &'a str) -> Vector2 {
        let map = self.build_map();

        *map.iter()
            .find_map(|(loc, position)| {
                if *loc == location {
                    Some(position)
                } else {
                    None
                }
            })
            .expect("Invalid location")
    }

    fn build_map(&self) -> HashMap<&'a str, Vector2> {
        let mut map = HashMap::new();

        loop {
            let position_count = map.len();

            for instruction in &self.instructions {
                match &instruction {
                    &Instruction::Absolute(location) => {
                        map.insert(location.location, location.position);
                    }
                    Instruction::Relative(location) => {
                        if let Some((location, position)) =
                            Self::calculate_relative_position(location, &map)
                        {
                            map.insert(location, position);
                        }
                    }
                    Instruction::Between(location) => {
                        if let Some((location, position)) =
                            Self::calculate_between_positions(location, &map)
                        {
                            map.insert(location, position);
                        }
                    }
                }
            }

            // If going through instructions does not add any more location to map, we have traverser the graph
            if map.len() == position_count {
                break;
            }
        }

        map
    }

    fn calculate_between_positions(
        BetweenLocation {
            location,
            left,
            right,
        }: &BetweenLocation<'a>,
        map: &HashMap<&'a str, Vector2>,
    ) -> Option<(&'a str, Vector2)> {
        let left = map.get(left);
        let right = map.get(right);

        if let Some(left) = left
            && let Some(right) = right
        {
            let position = left.between(right);

            // All locations have a position, nothing else can be infered
            return Some((location, position));
        }

        let position = map.get(location);

        if let Some(left) = left
            && let Some(position) = position
        {
            let delta = left.delta(position);
            let position = position.add(&delta);

            return Some((location, position));
        }

        if let Some(right) = right
            && let Some(position) = position
        {
            let delta = right.delta(position);
            let position = position.add(&delta);

            return Some((location, position));
        }

        None
    }

    fn calculate_relative_position(
        RelativeLocation {
            location,
            from,
            delta,
        }: &RelativeLocation<'a>,
        map: &HashMap<&'a str, Vector2>,
    ) -> Option<(&'a str, Vector2)> {
        if let Some(from_position) = map.get(from) {
            let position = from_position.add(delta);
            return Some((location, position));
        }

        if let Some(position) = map.get(location) {
            let from_position = position.sub(delta);
            return Some((from, from_position));
        }

        None
    }
}
