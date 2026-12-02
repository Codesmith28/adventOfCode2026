pub mod d1;

pub trait Solution {
    fn solve(&self, input: &[String]);
}

pub fn get_solution(day: u8) -> Option<Box<dyn Solution>> {
    match day {
        1 => Some(Box::new(d1::Day)),
        _ => None,
    }
}
