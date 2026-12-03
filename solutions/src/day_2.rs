use crate::DaySolution;
use std::fmt::{Display, Formatter};
use tap::Tap;

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
enum Colour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Display for Colour {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Colour::Red => "Red",
            Colour::Orange => "Orange",
            Colour::Yellow => "Yellow",
            Colour::Green => "Green",
            Colour::Blue => "Blue",
            Colour::Violet => "Violet",
        })
    }
}

impl Colour {
    fn position(&self) -> usize {
        match self {
            Colour::Red => 0,
            Colour::Orange => 1,
            Colour::Yellow => 2,
            Colour::Green => 3,
            Colour::Blue => 4,
            Colour::Violet => 5,
        }
    }

    fn sort_order(&self) -> usize {
        match self {
            Colour::Red => 5,
            Colour::Orange => 0,
            Colour::Yellow => 1,
            Colour::Green => 2,
            Colour::Blue => 3,
            Colour::Violet => 4,
        }
    }

    fn from(value: char) -> Option<Self> {
        match value {
            'r' => Some(Self::Red),
            'o' => Some(Self::Orange),
            'y' => Some(Self::Yellow),
            'g' => Some(Self::Green),
            'b' => Some(Self::Blue),
            'v' => Some(Self::Violet),
            _ => None,
        }
    }

    fn distance_to(&self, other: &Self) -> usize {
        let pos_self = self.position();
        let pos_other = other.position();

        if pos_self == pos_other {
            6
        } else if pos_self > pos_other {
            (6 - pos_self) + pos_other
        } else {
            pos_other - pos_self
        }
    }
}

#[derive(Debug)]
struct ColourAndDistance {
    colour: Colour,
    distance: u64,
}

impl ColourAndDistance {
    fn travel_to(&self, colour: &Colour) -> Self {
        let add = self.colour.distance_to(colour);
        Self {
            colour: *colour,
            distance: self.distance + (add as u64),
        }
    }
}

impl Default for ColourAndDistance {
    fn default() -> Self {
        Self {
            colour: Colour::Red,
            distance: 0,
        }
    }
}

pub struct DayTwoSolution;

impl DayTwoSolution {
    fn parse_program(input: &String) -> Vec<Colour> {
        input.chars().map(|c| Colour::from(c).unwrap()).collect()
    }
}

impl DaySolution for DayTwoSolution {
    fn solve_part_one(&self, input: &String) -> u64 {
        Self::parse_program(input)
            .iter()
            .fold(ColourAndDistance::default(), |acc, curr| {
                acc.travel_to(curr)
            })
            .distance
    }

    fn solve_part_two(&self, input: &String) -> u64 {
        let mut program = Self::parse_program(input);
        program.sort_by_key(|a| a.sort_order());
        program.reverse();
        program
            .iter()
            .fold(ColourAndDistance::default(), |acc, curr| {
                acc.travel_to(curr)
            })
            .distance
    }
}

#[cfg(test)]
mod day_2_tests {
    use super::*;

    #[test]
    fn solves_part_one_example_one() {
        let result = DayTwoSolution.solve_part_one(&"obbvb".into());
        assert_eq!(result, 16);
    }

    #[test]
    fn solves_part_one_example_two() {
        let result = DayTwoSolution.solve_part_one(&"roygbv".into());
        assert_eq!(result, 11);
    }

    #[test]
    fn solves_part_one_example_three() {
        let result = DayTwoSolution.solve_part_one(&"vbgyor".into());
        assert_eq!(result, 30);
    }

    #[test]
    fn solves_part_one_example_four() {
        let result = DayTwoSolution.solve_part_one(&"vvvvvv".into());
        assert_eq!(result, 35);
    }

    #[test]
    fn solves_part_two_example_one() {
        let result = DayTwoSolution.solve_part_two(&"vrvbvg".into());
        assert_eq!(result, 33);
    }

    #[test]
    fn solves_part_two_example_two() {
        let result = DayTwoSolution.solve_part_two(&"groovyyoyo".into());
        assert_eq!(result, 55);
    }

    #[test]
    fn solves_part_two_example_three() {
        let result = DayTwoSolution.solve_part_two(&"roygbvroygbvroygbv".into());
        assert_eq!(result, 103);
    }
}
