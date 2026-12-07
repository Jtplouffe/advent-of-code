use std::{
    cell::LazyCell,
    collections::{HashMap, HashSet},
};

const ID_ANCHORS: LazyCell<HashMap<usize, (usize, usize)>> =
    LazyCell::new(|| HashMap::from([(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]));

pub struct LightGrid {
    connections: HashMap<usize, HashSet<usize>>,
}

impl LightGrid {
    pub fn new(raw_connections: &str) -> Self {
        let mut connections = HashMap::<usize, HashSet<usize>>::new();

        for line in raw_connections.trim().lines() {
            let (source, targets) = line.split_once('-').expect("Invalid connection line");
            let source = source.parse().expect("Invalid source");

            for target in targets.split(',') {
                let target: usize = target.parse().expect("Invalid target");

                connections.entry(source).or_default().insert(target);
                connections.entry(target).or_default().insert(source);
            }
        }

        Self { connections }
    }

    pub fn middle_light_id(&self) -> usize {
        let mut remaining_light_ids: HashSet<_> = self.connections.keys().collect();

        // Remove all edges, meaning all ids that have less than 4 reference
        for (id, refs) in &self.connections {
            if refs.len() < 4 {
                remaining_light_ids.remove(id);
            }
        }

        while remaining_light_ids.len() > 1 {
            // TODO: make temp removal
            let mut to_remove = Vec::new();
            for (id, refs) in &self.connections {
                if !remaining_light_ids.contains(id) {
                    continue;
                }

                let any_ref_removed = refs
                    .iter()
                    .any(|ref_id| !remaining_light_ids.contains(ref_id));
                if any_ref_removed {
                    to_remove.push(id);
                    // remaining_light_ids.remove(id);
                }
            }

            for id in to_remove {
                remaining_light_ids.remove(id);
            }
        }

        **remaining_light_ids.iter().next().unwrap()
    }

    pub fn get_anchored_light_coordinates(&mut self, light_id: usize) -> (usize, usize) {
        let id_anchors = ID_ANCHORS;

        // Absolutly atrocious but it works: brute force finding grid where all anchors have the same delta to their "relative" coordinates.
        // Since the connections and their refs are stored using hashes, re-creating a new grid will randomly have a different orientation, so we can brute force
        // until we have the right one.
        for _ in 0..200 {
            let grid = self.build_grid();

            let anchor_deltas: Vec<_> = id_anchors
                .iter()
                .map(|(anchor_id, &(anchor_x, anchor_y))| {
                    let (x, y) = self
                        .get_light_coordinates(*anchor_id, &grid)
                        .expect("Could not find light coordinates");

                    if x > anchor_x || y > anchor_y {
                        (0, 0)
                    } else {
                        (anchor_x - x, anchor_y - y)
                    }
                })
                .collect();

            let is_position_correct = anchor_deltas[1..]
                .iter()
                .all(|&delta| delta == anchor_deltas[0]);
            if !is_position_correct {
                self.shuffle();
                continue;
            }

            let (dx, dy) = anchor_deltas[0];
            let (x, y) = self
                .get_light_coordinates(light_id, &grid)
                .expect("Could not find light coordinates");
            return (x + dx, y + dy);
        }

        unreachable!("Could not find proper grid orientation");
    }

    fn shuffle(&mut self) {
        let new_connections = self
            .connections
            .iter()
            .map(|(&key, value)| (key, value.iter().copied().collect()))
            .collect();

        self.connections = new_connections;
    }

    fn get_light_coordinates(
        &self,
        light_id: usize,
        grid: &[Vec<usize>],
    ) -> Option<(usize, usize)> {
        for (y, row) in grid.iter().enumerate() {
            for (x, id) in row.iter().enumerate() {
                if *id == light_id {
                    return Some((x, y));
                }
            }
        }

        None
    }

    fn build_grid(&self) -> Vec<Vec<usize>> {
        let first_row = self.build_first_grid_row();
        let expected_row_count = self.connections.len() / first_row.len();
        let mut used_ids: HashSet<_> = first_row.iter().copied().collect();
        let mut grid = vec![first_row];

        while grid.len() < expected_row_count {
            let next_row = self.build_grid_next_row(grid.last().unwrap(), &used_ids);
            used_ids.extend(&next_row);
            grid.push(next_row);
        }

        grid
    }

    fn build_first_grid_row(&self) -> Vec<usize> {
        let first_corner = self
            .connections
            .iter()
            .find_map(|(id, refs)| if refs.len() <= 2 { Some(id) } else { None })
            .expect("Could not find first corner");

        let mut row = vec![*first_corner];

        // While either the row contains only the first border, or the row does not end with a border
        while row.len() <= 1
            || self
                .connections
                .get(row.last().unwrap())
                .is_none_or(|refs| refs.len() >= 3)
        {
            let next_border = self
                .connections
                .get(row.last().unwrap())
                .expect("Invalid latest id")
                .iter()
                .find(|next_id| {
                    self.connections
                        .get(next_id)
                        .is_some_and(|next_refs| next_refs.len() < 4)
                        && !row.contains(next_id)
                })
                .expect("Could not find next border");
            row.push(*next_border);
        }

        row
    }

    fn build_grid_next_row(&self, previous_row: &[usize], used_ids: &HashSet<usize>) -> Vec<usize> {
        let mut row = Vec::with_capacity(previous_row.len());

        let first_id = self
            .connections
            .iter()
            .find_map(|(id, refs)| {
                if !used_ids.contains(id) && refs.len() < 4 && refs.contains(&previous_row[0]) {
                    Some(id)
                } else {
                    None
                }
            })
            .expect("Could not find first id of row");

        row.push(*first_id);

        for top_id in &previous_row[1..] {
            let left_id = row.last().unwrap();
            let next_id = self
                .connections
                .iter()
                .find_map(|(id, refs)| {
                    if !used_ids.contains(id)
                        && !row.contains(id)
                        && refs.contains(left_id)
                        && refs.contains(top_id)
                    {
                        Some(id)
                    } else {
                        None
                    }
                })
                .expect("Could not find next id");
            row.push(*next_id);
        }

        row
    }
}
