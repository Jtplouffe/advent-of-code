use std::collections::HashSet;

use rayon::iter::{IntoParallelRefIterator, ParallelIterator};

pub struct Forest {
    trees: HashSet<(usize, usize)>,
    width: usize,
    height: usize,
}

impl Forest {
    pub fn new(raw_grid: &str) -> Self {
        let mut trees = HashSet::new();

        let mut max_y = 0;
        let mut max_x = 0;

        for (y, line) in raw_grid.trim().lines().enumerate() {
            for (x, char) in line.chars().enumerate() {
                if char != '#' {
                    continue;
                }

                trees.insert((x, y));

                if y > max_y {
                    max_y = y
                }

                if x > max_x {
                    max_x = x
                }
            }
        }

        Self {
            trees,
            width: max_x + 1,
            height: max_y + 1,
        }
    }

    pub fn strict_grid_aligned_square_count(&self) -> usize {
        self.trees
            .par_iter()
            .map(|&tree| self.count_strict_squares_from_first_corner(tree))
            .sum()
    }

    pub fn loose_grid_aligned_square_count(&self) -> usize {
        self.trees
            .par_iter()
            .map(|&tree| self.count_loose_squares_from_fist_corner(tree))
            .sum()
    }

    fn count_strict_squares_from_first_corner(&self, (x, y): (usize, usize)) -> usize {
        let mut count = 0;
        let max_size = (self.width - 1 - x).min(self.height - 1 - y);

        for size in 1..=max_size {
            let top_right = (x + size, y);
            let bottom_left = (x, y + size);
            let bottom_right = (x + size, y + size);

            if self.trees.contains(&top_right)
                && self.trees.contains(&bottom_left)
                && self.trees.contains(&bottom_right)
            {
                count += 1;
            }
        }

        count
    }

    fn count_loose_squares_from_fist_corner(&self, (x, y): (usize, usize)) -> usize {
        let mut count = 0;

        for &(tx, ty) in &self.trees {
            if (tx == x && ty == y) || tx < x || ty <= y {
                // First corner is not in first quadrant
                continue;
            }

            let dx = tx - x;
            let dy = ty - y;

            if dy > x {
                continue;
            }

            let bottom_right = (tx - dy, ty + dx);
            let bottom_left = (x - dy, y + dx);

            if self.trees.contains(&bottom_right) && self.trees.contains(&bottom_left) {
                count += 1;
            }
        }

        count
    }
}
