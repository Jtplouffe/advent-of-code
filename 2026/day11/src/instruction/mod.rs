use crate::instruction::{condition::Condition, instruction_type::InstructionType};

mod condition;
mod instruction_type;

pub struct Instruction {
    typ: InstructionType,
    condition: Option<Condition>,
}

impl Instruction {
    pub fn evaluate(&self, accumulator: isize) -> isize {
        if self
            .condition
            .as_ref()
            .is_some_and(|condition| !condition.evaluate(accumulator))
        {
            return accumulator;
        }

        self.typ.evaluate(accumulator)
    }
}

impl From<&str> for Instruction {
    fn from(value: &str) -> Self {
        let instruction = value.strip_prefix("acc = ").expect("Invalid intruction");

        if instruction.contains(" if ") {
            let (instruction, condition) = instruction.split_once(" if ").unwrap();

            Self {
                typ: InstructionType::from(instruction),
                condition: Some(Condition::from(condition)),
            }
        } else {
            Self {
                typ: InstructionType::from(instruction),
                condition: None,
            }
        }
    }
}
