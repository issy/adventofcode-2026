use crate::DaySolution;

pub struct DayFourSolution;

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
enum Colour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Colour {
    fn parse(v: char) -> Option<Self> {
        match v {
            'r' => Some(Self::Red),
            'o' => Some(Self::Orange),
            'y' => Some(Self::Yellow),
            'g' => Some(Self::Green),
            'b' => Some(Self::Blue),
            'v' => Some(Self::Violet),
            '?' => None,
            _ => None,
        }
    }
}

impl DaySolution for DayFourSolution {
    fn solve_part_one(&self, input: &String) -> u64 {
        todo!()
    }

    fn solve_part_two(&self, input: &String) -> u64 {
        todo!()
    }
}

#[cfg(test)]
mod day_4_tests {
    use super::*;

    #[test]
    fn solves_part_one_example_one() {
        let input = "o??v???y";
        let result = DayFourSolution.solve_part_one(&input.to_string());
        assert_eq!(result, 5);
    }

    #[test]
    fn solves_part_one_example_two() {
        let input = "??bg?v??";
        let result = DayFourSolution.solve_part_one(&input.to_string());
        assert_eq!(result, 4);
    }

    #[test]
    fn solves_part_one_example_three() {
        let input = "??b?????";
        let result = DayFourSolution.solve_part_one(&input.to_string());
        assert_eq!(result, 1);
    }

    #[test]
    fn solves_part_one_example_four() {
        let input = "???";
        let result = DayFourSolution.solve_part_one(&input.to_string());
        assert_eq!(result, 1);
    }

    #[test]
    fn solves_part_one_example_five() {
        let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        let result = DayFourSolution.solve_part_one(&input.to_string());
        assert_eq!(result, 16);
    }
}
