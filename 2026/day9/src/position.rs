#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub struct Position {
    pub x: isize,
    pub y: isize,
}

impl Position {
    pub const fn new(x: isize, y: isize) -> Self {
        Self { x, y }
    }

    pub fn add(&self, dx: isize, dy: isize) -> Self {
        Self::new(self.x + dx, self.y + dy)
    }

    pub fn position_factor(&self) -> isize {
        self.y + 1 + self.x * 1000
    }
}
