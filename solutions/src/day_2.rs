use crate::DaySolution;
use std::fmt::{Display, Formatter};

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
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
    fn route_order() -> Vec<Self> {
        vec![
            Self::Red,
            Self::Orange,
            Self::Yellow,
            Self::Green,
            Self::Blue,
            Self::Violet,
        ]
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

    fn position(&self) -> usize {
        Self::route_order().iter().position(|e| e.eq(self)).unwrap()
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
        todo!()
    }
}

#[cfg(test)]
mod tests {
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
