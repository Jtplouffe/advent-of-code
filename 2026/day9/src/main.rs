use crate::board::Board;

mod board;
mod position;
mod trace;

fn main() {
    let input = include_str!("./input");

    let mut board = Board::from(input);
    board.repair_partially();

    let partially_repaired_print_time = board.get_print_time();

    println!("Part 1: {partially_repaired_print_time}");
}
