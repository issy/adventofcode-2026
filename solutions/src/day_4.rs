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

struct Barcode {
    vec: Vec<Option<Colour>>,
}

impl Barcode {
    fn from(value: Vec<Option<Colour>>) -> Self {
        Self { vec: value }
    }

    fn from_pattern(pattern: Pattern) -> Self {
        Self::from(pattern._pattern.iter().map(|c| Some(*c)).collect())
    }

    fn parse(value: &String) -> Self {
        Self {
            vec: value
                .trim_end_matches('?')
                .chars()
                .map(|c| Colour::parse(c).unwrap())
                .collect(),
        }
    }

    fn iter(&self) -> impl Iterator<Item = &Option<Colour>> {
        self.vec.iter()
    }

    fn len(&self) -> usize {
        self.vec.len()
    }
}

impl FromIterator<Option<Colour>> for Barcode {
    fn from_iter<T: IntoIterator<Item = Option<Colour>>>(iter: T) -> Self {
        Self::from(iter.into_iter().collect::<Vec<_>>())
    }
}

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
        for (a, b) in variant.iter().zip(barcode.iter()) {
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
    if initial_size <= 1 {
        return Ok(1);
    }
    let mut possibilities = distinct_members
        .clone()
        .iter()
        .map(|c| Pattern::new(*c))
        .collect::<Vec<_>>();
    for size in 1..=barcode.len() {
        let new_possibilities = possibilities
            .iter()
            .flat_map(|p| {
                distinct_members
                    .iter()
                    .map(|c| p.branch(*c))
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        if size >= initial_size
            && new_possibilities
                .iter()
                .any(|p| pattern_matches_barcode(barcode, p))
        {
            return Ok(size);
        }
        possibilities = new_possibilities;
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
        todo!();
        // self.parse_barcodes(&input.replace("\n", ""))
        //     .first()
        //     .map(|barcode| find_shortest_pattern_length_for_barcode(barcode).unwrap() as u64)
        //     .unwrap()
    }
}

#[cfg(test)]
mod day_4_tests {
    use super::*;

    // #[test]
    fn solves_part_one_example_one() {
        let input = "rgbrgbrgbr";
        let result = DayFourSolution.solve_part_one(&input.to_string());
        assert_eq!(result, 3);
    }

    // #[test]
    fn solves_part_one_example_two() {
        let input = "?rv";
        let result = DayFourSolution.solve_part_one(&input.to_string());
        assert_eq!(result, 2);
    }

    // #[test]
    fn solves_part_one_example_three() {
        let input = "o??v???y";
        let result = DayFourSolution.solve_part_one(&input.to_string());
        assert_eq!(result, 5);
    }

    // #[test]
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

    // #[test]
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

    // #[test]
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

    #[test]
    fn pattern_does_match_barcode() {
        let barcode = Barcode::parse(&"??bg?v??".to_string());
        assert_eq!(barcode.vec[0], None);
        assert_eq!(barcode.vec[1], None);
        assert_eq!(barcode.vec[2], Some(Colour::Blue));
        assert_eq!(barcode.vec[3], Some(Colour::Green));
        let pattern = Pattern::new(Colour::Blue)
            .branch(Colour::Green);
        let result = pattern_matches_barcode(&barcode, &pattern);
        assert_eq!(result, true);
    }
}
