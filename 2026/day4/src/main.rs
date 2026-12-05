use crate::barcode::Barcode;

mod barcode;

fn main() {
    let input = include_str!("./input").trim();

    let total_instruction_count: usize = input
        .lines()
        .map(Barcode::new)
        .map(|code| code.instruction_count())
        .sum();

    let single_raw_barcode: String = input.chars().filter(|c| !c.is_whitespace()).collect();
    let single_barcode_instruction_count = Barcode::new(&single_raw_barcode).instruction_count();

    println!("Part 1: {total_instruction_count}");
    println!("Part 2: {single_barcode_instruction_count}");
}
