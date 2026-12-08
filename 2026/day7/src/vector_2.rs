#[derive(Clone, Copy)]
pub struct Vector2 {
    pub x: isize,
    pub y: isize,
}

impl Vector2 {
    pub fn new(x: isize, y: isize) -> Self {
        Self { x, y }
    }

    pub fn add(&self, other: &Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }

    pub fn sub(&self, other: &Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y)
    }

    pub fn between(&self, other: &Self) -> Self {
        let dx = other.x - self.x;
        let dy = other.y - self.y;

        Self::new(self.x + dx / 2, self.y + dy / 2)
    }

    pub fn delta(&self, other: &Self) -> Self {
        let dx = other.x - self.x;
        let dy = other.y - self.y;

        Self::new(dx, dy)
    }
}
