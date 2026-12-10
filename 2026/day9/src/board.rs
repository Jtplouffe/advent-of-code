use std::collections::HashMap;

use crate::{position::Position, trace::Trace};

pub struct Board {
    grid: HashMap<Position, Trace>,
}

impl Board {
    pub fn repair_partially(&mut self) {
        loop {
            let mut new_repairs = Vec::new();

            for (position, trace) in &self.grid {
                if trace != &Trace::Damaged {
                    continue;
                }

                if let Some(repaired_trace) = self.infer_broken_trace(position) {
                    new_repairs.push((*position, repaired_trace));
                }
            }

            if new_repairs.is_empty() {
                break;
            }

            self.grid.extend(new_repairs);
        }
    }

    pub fn get_print_time(&self) -> isize {
        self.grid
            .iter()
            .map(|(position, trace)| {
                trace.base_print_time().unwrap_or(0) * position.position_factor()
            })
            .sum()
    }

    fn infer_broken_trace(&self, position: &Position) -> Option<Trace> {
        assert_eq!(self.grid.get(position), Some(&Trace::Damaged));

        let up = self.grid.get(&position.add(0, -1));
        let is_up = up.is_some_and(|up| up.connects_down());
        let is_not_up = up.is_none_or(|up| !up.connects_down() && up != &Trace::Damaged);

        let down = self.grid.get(&position.add(0, 1));
        let is_down = down.is_some_and(|down| down.connects_up());
        let is_not_down = down.is_none_or(|down| !down.connects_up() && down != &Trace::Damaged);

        let left = self.grid.get(&position.add(-1, 0));
        let is_left = left.is_some_and(|left| left.connects_right());
        let is_not_left = left.is_none_or(|left| !left.connects_right() && left != &Trace::Damaged);

        let right = self.grid.get(&position.add(1, 0));
        let is_right = right.is_some_and(|right| right.connects_left());
        let is_not_right =
            right.is_none_or(|right| !right.connects_left() && right != &Trace::Damaged);

        let can_connect_only_two = [is_up, is_down, is_left, is_right]
            .iter()
            .filter(|&&is| is)
            .count()
            == 2;
        if can_connect_only_two {
            match (is_up, is_down, is_left, is_right) {
                (true, true, false, false) => return Some(Trace::Vertical),
                (false, false, true, true) => return Some(Trace::Horizontal),

                (true, false, true, false) => return Some(Trace::LeftUp),
                (true, false, false, true) => return Some(Trace::RightUp),

                (false, true, true, false) => return Some(Trace::LeftDown),
                (false, true, false, true) => return Some(Trace::RightDown),

                _ => {}
            };
        }

        let cannot_connect_only_two = [is_not_up, is_not_down, is_not_left, is_not_right]
            .iter()
            .filter(|&&is_not| !is_not)
            .count()
            == 2;

        if cannot_connect_only_two {
            match (is_not_up, is_not_down, is_not_left, is_not_right) {
                (true, true, false, false) => return Some(Trace::Horizontal),
                (false, false, true, true) => return Some(Trace::Vertical),

                (true, false, true, false) => return Some(Trace::RightDown),
                (true, false, false, true) => return Some(Trace::LeftDown),

                (false, true, true, false) => return Some(Trace::RightUp),
                (false, true, false, true) => return Some(Trace::LeftUp),

                _ => {}
            };
        }

        None
    }
}

impl From<&str> for Board {
    fn from(value: &str) -> Self {
        let mut grid = HashMap::new();

        for (y, line) in value.lines().enumerate() {
            for (x, raw_trace) in line.chars().enumerate() {
                let trace = Trace::new(raw_trace);
                grid.insert(Position::new(x as isize, y as isize), trace);
            }
        }

        Self { grid }
    }
}
