pub enum Condition {
    AccumulatorLowerThan(isize),
    AccumulatorGreaterThan(isize),
}

impl Condition {
    pub fn evaluate(&self, accumulator: isize) -> bool {
        match *self {
            Condition::AccumulatorLowerThan(value) => accumulator < value,
            Condition::AccumulatorGreaterThan(value) => accumulator > value,
        }
    }
}

impl From<&str> for Condition {
    fn from(value: &str) -> Self {
        if let Some(value) = value.strip_prefix("acc < ") {
            let value = value.parse().expect("Invalid lower than value");
            return Self::AccumulatorLowerThan(value);
        }

        if let Some(value) = value.strip_prefix("acc > ") {
            let value = value.parse().expect("Invalid greater than value");
            return Self::AccumulatorGreaterThan(value);
        }

        unreachable!("Invalid condition: {value}")
    }
}
