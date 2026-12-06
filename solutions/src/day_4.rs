use crate::DaySolution;
use std::collections::HashSet;
use std::fmt::{Display, Formatter};
use std::ops::Index;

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
        let c = match self {
            Colour::Red => "r",
            Colour::Orange => "o",
            Colour::Yellow => "y",
            Colour::Green => "g",
            Colour::Blue => "b",
            Colour::Violet => "v",
        };
        f.write_str(c)
    }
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

#[derive(Debug, Clone)]
struct Pattern {
    _pattern: Vec<Colour>,
}

impl PartialEq for Pattern {
    fn eq(&self, other: &Self) -> bool {
        let size = self._pattern.len();
        if size.ne(&other._pattern.len()) {
            return false;
        }
        for offset_size in 0..size {
            let mut found_match = true;
            for (i, c) in self._pattern.iter().enumerate() {
                let other_index = i % offset_size;
                let other_item = other._pattern.index(other_index);
                if other_item.ne(c) {
                    found_match = false;
                    break;
                }
            }
            if found_match {
                return true;
            }
        }
        false
    }
}

impl Pattern {
    fn new(c: Colour) -> Self {
        Self { _pattern: vec![c] }
    }

    fn branch(&self, colour: Colour) -> Self {
        let mut p = self._pattern.clone();
        p.push(colour);
        Self { _pattern: p }
    }

    fn offsets(&self) -> impl Iterator<Item = Vec<&Colour>> {
        (0..self._pattern.len()).map(|offset_size| {
            let mut new_pattern = Vec::with_capacity(self._pattern.len());
            for i in 0..self._pattern.len() {
                let original_index = (i + offset_size) % self._pattern.len();
                let item = self._pattern.index(original_index);
                new_pattern.push(item);
            }
            new_pattern
        })
    }

    fn len(&self) -> usize {
        self._pattern.len()
    }
}

fn pattern_matches_barcode(barcode: &Barcode, pattern: &Pattern) -> bool {
    for variant in pattern.offsets() {
        for (a, b) in variant.iter().zip(barcode) {
            if let Some(b) = b {
                if *a != b {
                    return false;
                }
            }
        }
    }
    true
}

fn find_shortest_pattern_length_for_barcode(barcode: &Barcode) -> Result<usize, ()> {
    let distinct_members = barcode.iter().filter_map(|o| *o).collect::<HashSet<_>>();
    let initial_size = distinct_members.len();
    if initial_size == 0 {
        return Ok(1);
    }
    let mut possibilities = distinct_members
        .clone()
        .iter()
        .map(|c| Pattern::new(*c))
        .collect::<Vec<_>>();
    if let Some(p) = possibilities
        .iter()
        .find(|p| pattern_matches_barcode(barcode, p))
    {
        return Ok(p.len());
    }
    for size in 1..=barcode.len() {
        let current_possibilities = possibilities.clone();
        let mut new_possibilities = Vec::new();
        for c in &distinct_members {
            for p in &current_possibilities {
                let branch = p.branch(*c);
                if size >= initial_size {
                    if pattern_matches_barcode(barcode, p) {
                        return Ok(branch.len());
                    }
                }
                new_possibilities.push(branch);
            }
        }
        possibilities.append(&mut new_possibilities);
    }
    Err(())
}

pub struct DayFourSolution;

impl DayFourSolution {
    fn parse_barcode(&self, line: &str) -> Barcode {
        line.trim_end_matches('?')
            .chars()
            .map(|c| Colour::parse(c).unwrap())
            .collect()
    }

    fn parse_barcodes(&self, input: &str) -> Vec<Barcode> {
        input.lines().map(|line| self.parse_barcode(line)).collect()
    }
}

impl DaySolution for DayFourSolution {
    fn solve_part_one(&self, input: &String) -> u64 {
        let barcodes = self.parse_barcodes(input);
        barcodes
            .iter()
            .map(|barcode| find_shortest_pattern_length_for_barcode(barcode).unwrap() as u64)
            .sum()
    }

    fn solve_part_two(&self, input: &String) -> u64 {
        self.parse_barcodes(&input.replace("\n", ""))
            .first()
            .map(|barcode| find_shortest_pattern_length_for_barcode(barcode).unwrap() as u64)
            .unwrap()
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

    #[test]
    fn solves_part_two() {
        let input = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
        let result = DayFourSolution.solve_part_two(&input.to_string());
        assert_eq!(result, 16);
    }
}
