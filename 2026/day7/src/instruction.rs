use crate::vector_2::Vector2;

pub struct AbsoluteLocation<'a> {
    pub location: &'a str,
    pub position: Vector2,
}

pub struct RelativeLocation<'a> {
    pub location: &'a str,
    pub from: &'a str,
    pub delta: Vector2,
}

pub struct BetweenLocation<'a> {
    pub location: &'a str,
    pub left: &'a str,
    pub right: &'a str,
}

pub enum Instruction<'a> {
    Absolute(AbsoluteLocation<'a>),
    Relative(RelativeLocation<'a>),
    Between(BetweenLocation<'a>),
}

impl<'a> Instruction<'a> {
    pub fn new(raw_instruction: &'a str) -> Self {
        let (location, rest) = raw_instruction
            .split_once(' ')
            .expect("Invalid instruction");

        // Absolute location
        if let Some(coords) = rest.strip_prefix("is at ") {
            let (x, y) = coords.split_once(',').expect("Invalid coords");
            let x = x.parse().expect("Invalid x");
            let y = y.parse().expect("Invalid y");

            return Self::Absolute(AbsoluteLocation {
                location,
                position: Vector2::new(x, y),
            });
        }

        // Between location
        if let Some(rest) = rest.strip_prefix("is between ") {
            let (left, right) = rest
                .split_once(" and ")
                .expect("Invalid between instruction");

            return Self::Between(BetweenLocation {
                location,
                left,
                right,
            });
        }

        // Relative location
        if let Some(rest) = rest.strip_prefix("is ") {
            let (delta, from) = rest
                .split_once(" from ")
                .expect("Invalid relative location");
            let (x, y) = delta.split_once(',').expect("Invaild delta");
            let x = x.parse().expect("Invaild x");
            let y = y.parse().expect("Invaild y");

            return Self::Relative(RelativeLocation {
                location,
                from,
                delta: Vector2::new(x, y),
            });
        }

        unreachable!("Invalid instruction: {raw_instruction}");
    }
}
