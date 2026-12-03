pub mod d1;
pub mod d2;
pub mod d3;

pub trait Solution {
    fn solve(&self, input: &[String]);
}

pub fn get_solution(day: u8) -> Option<Box<dyn Solution>> {
    match day {
        1 => Some(Box::new(d1::Day)),
        2 => Some(Box::new(d2::Day)),
        3 => Some(Box::new(d3::Day)),
        _ => None,
    }
}
