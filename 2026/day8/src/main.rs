use crate::password_generator::PasswordGenerator;

mod password_generator;

fn main() {
    let input = include_str!("./input").trim();

    let password_generator = PasswordGenerator::new(input);

    let weak_password = password_generator.generate_weak_password();
    let strong_password = password_generator.generate_strong_password();

    println!("Part 1: {weak_password}");
    println!("Part 1: {strong_password}");
}
