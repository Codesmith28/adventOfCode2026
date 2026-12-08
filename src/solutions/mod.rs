pub mod d1;
pub mod d2;
pub mod d3;
pub mod d4;
pub mod d5;
pub mod d6;
pub mod d7;

pub trait Solution {
    fn solve(&self, input: &[String]);
}

pub fn get_solution(day: u8) -> Option<Box<dyn Solution>> {
    match day {
        1 => Some(Box::new(d1::Day)),
        2 => Some(Box::new(d2::Day)),
        3 => Some(Box::new(d3::Day)),
        4 => Some(Box::new(d4::Day)),
        5 => Some(Box::new(d5::Day)),
        6 => Some(Box::new(d6::Day)),
        7 => Some(Box::new(d7::Day)),
        _ => None,
    }
}
