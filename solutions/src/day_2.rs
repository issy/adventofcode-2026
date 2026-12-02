use crate::DaySolution;

#[derive(Debug)]
enum Colour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Colour {
    fn from(value: &str) -> Option<Self> {
        match value {
            "r" => Some(Self::Red),
            "o" => Some(Self::Orange),
            "y" => Some(Self::Yellow),
            "g" => Some(Self::Green),
            "b" => Some(Self::Blue),
            "v" => Some(Self::Violet),
            _ => None
        }
    }
}

pub struct DayTwoSolution;

impl DaySolution for DayTwoSolution {
    fn solve_part_one(&self, input: &String) -> u64 {
        todo!()
    }

    fn solve_part_two(&self, input: &String) -> u64 {
        todo!()
    }
}
