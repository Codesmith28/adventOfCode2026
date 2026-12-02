mod common;
mod solutions;

use std::env;

fn main() {
    let day: u8 = env::args()
        .nth(1)
        .expect("Usage: cargo run -- <day>")
        .parse()
        .expect("Day must be a number");

    let solution = solutions::get_solution(day)
        .unwrap_or_else(|| panic!("No solution for day {day}"));

    let input = common::read_input(day);
    solution.solve(&input);
}
