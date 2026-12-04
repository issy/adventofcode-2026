use std::collections::{HashMap, HashSet};
use crate::DaySolution;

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
    fn parse(v: char) -> Result<Option<Self>, ()> {
        match v {
            'r' => Ok(Some(Self::Red)),
            'o' => Ok(Some(Self::Orange)),
            'y' => Ok(Some(Self::Yellow)),
            'g' => Ok(Some(Self::Green)),
            'b' => Ok(Some(Self::Blue)),
            'v' => Ok(Some(Self::Violet)),
            '?' => Ok(None),
            _ => Err(()),
        }
    }
}

type Barcode = Vec<Option<Colour>>;

pub struct DayFourSolution;

impl DayFourSolution {
    fn parse_barcode(&self, line: &str) -> Barcode {
        line.chars().map(|c| Colour::parse(c).unwrap()).collect()
    }

    fn parse_barcodes(&self, input: &str) -> Vec<Barcode> {
        input.lines().map(|line| self.parse_barcode(line)).collect()
    }
}

impl DaySolution for DayFourSolution {
    fn solve_part_one(&self, input: &String) -> u64 {
        let barcodes = self.parse_barcodes(input);
        barcodes.iter().map(|barcode| {
            let offsets = barcode.iter().enumerate().fold(HashMap::new(), |mut acc, (i, c)| {
                if let Some(c) = c {
                    acc.entry(*c).or_insert(Vec::new()).push(i);
                }
                acc
            });
            let colours = offsets.keys().collect::<HashSet<_>>();

        }).sum()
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
        let input = "rgbrgbrgbr";
        let result = DayFourSolution.solve_part_one(&input.to_string());
        assert_eq!(result, 3);
    }

    #[test]
    fn solves_part_one_example_two() {
        let input = "?rv";
        let result = DayFourSolution.solve_part_one(&input.to_string());
        assert_eq!(result, 2);
    }

    #[test]
    fn solves_part_one_example_three() {
        let input = "o??v???y";
        let result = DayFourSolution.solve_part_one(&input.to_string());
        assert_eq!(result, 5);
    }

    #[test]
    fn solves_part_one_example_four() {
        let input = "??bg?v??";
        let result = DayFourSolution.solve_part_one(&input.to_string());
        assert_eq!(result, 4);
    }

    #[test]
    fn solves_part_one_example_five() {
        let input = "??b?????";
        let result = DayFourSolution.solve_part_one(&input.to_string());
        assert_eq!(result, 1);
    }

    #[test]
    fn solves_part_one_example_six() {
        let input = "???";
        let result = DayFourSolution.solve_part_one(&input.to_string());
        assert_eq!(result, 1);
    }

    #[test]
    fn solves_part_one_example_seven() {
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
