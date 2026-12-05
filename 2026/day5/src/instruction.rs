#[derive(Eq, PartialEq, Hash)]
pub enum Instruction<'a> {
    Push(usize),
    Multiplication(usize),
    Division(usize),
    Replacement(&'a str, &'a str),
    Octal,
    Backspace,
}

impl<'a> Instruction<'a> {
    pub fn new(raw_instruction: &'a str) -> Self {
        if !raw_instruction.starts_with('[') || !raw_instruction.ends_with(']') {
            panic!("Invalid instruction");
        }

        let instruction = &raw_instruction[1..raw_instruction.len() - 1];

        if let Some(value) = instruction.strip_prefix('*') {
            return Self::Multiplication(value.parse().unwrap());
        }

        if let Some(value) = instruction.strip_prefix('/') {
            return Self::Division(value.parse().unwrap());
        }

        let replacement_split = instruction.split_once("->");
        if let Some((left, right)) = replacement_split {
            return Self::Replacement(left, right);
        }

        match instruction {
            "oct" => Self::Octal,
            "bksp" => Self::Backspace,
            value => Self::Push(value.parse().expect("Invalid push value")),
        }
    }

    pub fn apply(&self, display: usize) -> usize {
        match self {
            Instruction::Push(value) => format!("{display}{value}").parse().unwrap(),
            Instruction::Multiplication(value) => display * value,
            Instruction::Division(value) => display / value,
            Instruction::Replacement(from, to) => {
                display.to_string().replace(from, to).parse().unwrap()
            }
            Instruction::Octal => format!("{display:o}").parse().unwrap(),
            Instruction::Backspace => {
                let mut value = display.to_string();
                value.pop();

                if value.is_empty() {
                    0
                } else {
                    value.parse().unwrap()
                }
            }
        }
    }
}
