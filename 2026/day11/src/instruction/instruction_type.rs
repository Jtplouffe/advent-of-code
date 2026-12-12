pub enum InstructionType {
    AddAccumulator(isize),
    SubtractAccumulator(isize),
}

impl InstructionType {
    pub fn evaluate(&self, accumulator: isize) -> isize {
        match self {
            InstructionType::AddAccumulator(value) => value + accumulator,
            InstructionType::SubtractAccumulator(value) => value - accumulator,
        }
    }
}

impl From<&str> for InstructionType {
    fn from(value: &str) -> Self {
        if let Some(value) = value.strip_prefix("acc + ") {
            let value = value.parse().expect("Invalid addition value");
            return Self::AddAccumulator(value);
        }

        if let Some(value) = value.strip_suffix(" - acc") {
            let value = value.parse().expect("Invalid subtraction value");
            return Self::SubtractAccumulator(value);
        }

        unreachable!("Invalid instruction: {value}")
    }
}
