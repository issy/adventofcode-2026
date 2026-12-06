use crate::DaySolution;
use std::collections::HashMap;
use std::fmt::{Display, Formatter};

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

pub struct DayFourSolution;

impl DayFourSolution {
    fn parse_barcode(&self, line: &str) -> Barcode {
        line.trim_end_matches('?').chars().map(|c| Colour::parse(c).unwrap()).collect()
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
            .for_each(|barcode| {
                let start_index = barcode.iter().enumerate().find(|(_, o)| o.is_some()).map(|(i, _)| i).unwrap_or(0);
                let offsets = barcode
                    .iter()
                    .enumerate()
                    .fold(HashMap::new(), |mut acc, (i, c)| {
                        if let Some(c) = c {
                            acc.entry(*c).or_insert(Vec::new()).push(i);
                        }
                        acc
                    });
                let chunks = barcode
                    .chunk_by(|a, b| a.is_some().eq(&b.is_some()))
                    .collect::<Vec<_>>();
                println!("{}", input);
                println!(
                    "Chunks: {}",
                    chunks
                        .iter()
                        .map(|chunk| format!(
                            "[{}]",
                            chunk
                                .iter()
                                .map(|o| match o {
                                    Some(c) => format!("{}", c),
                                    None => "?".to_string(),
                                })
                                .collect::<Vec<_>>()
                                .join(", ")
                        ))
                        .collect::<Vec<_>>()
                        .join(", ")
                );
            });
        0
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
        // o??v???y
        // o = 0
        // v = 3
        // y = 7
        // 7 | 3 | 0 = 7
        let result = DayFourSolution.solve_part_one(&input.to_string());
        assert_eq!(result, 5);
    }

    #[test]
    fn solves_part_one_example_four() {
        let input = "??bg?v??";
        // ??bg?v??
        //   bg?v
        // xvbgxvbg
        // b = 0
        // g = 1
        // v = 3
        // 3 | 1 | 0 = 3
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
