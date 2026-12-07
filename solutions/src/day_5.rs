use crate::DaySolution;
use std::collections::HashSet;
use std::ops::Div;

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
enum Instruction {
    Append(u64),
    Multiply(u64),
    DivideFloor(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}

impl Instruction {
    fn parse(value: &str) -> Self {
        if value.eq("bksp") {
            Self::Backspace
        } else if value.eq("oct") {
            Self::Octal
        } else if value.starts_with('*') {
            Self::Multiply(value.trim_start_matches('*').parse().unwrap())
        } else if value.starts_with('/') {
            Self::DivideFloor(value.trim_start_matches('/').parse().unwrap())
        } else if value.contains("->") {
            let split: Vec<_> = value
                .split("->")
                .map(|d| d.parse::<u64>().unwrap())
                .collect();
            Self::Replace(split[0], split[1])
        } else if let Ok(v) = value.parse::<u64>() {
            Self::Append(v)
        } else {
            panic!("Failed to parse {}", value)
        }
    }

    fn apply(&self, value: &u64) -> u64 {
        match self {
            Instruction::Append(v) => (value * 10) + v,
            Instruction::Multiply(v) => value * v,
            Instruction::DivideFloor(v) => value.div(v),
            Instruction::Replace(a, b) => value
                .to_string()
                .replace(&a.to_string(), &*b.to_string())
                .parse::<u64>()
                .unwrap(),
            Instruction::Octal => format!("{:o}", value).parse::<u64>().unwrap(),
            Instruction::Backspace => value.div(10),
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
struct Recipe {
    vec: Vec<Instruction>,
}

impl Recipe {
    fn new(instruction: Instruction) -> Self {
        Self {
            vec: vec![instruction],
        }
    }

    fn len(&self) -> usize {
        self.vec.len()
    }

    fn branch(&self, instruction: Instruction) -> Self {
        let mut n = self.vec.clone();
        n.push(instruction);
        Self { vec: n }
    }

    fn execute(&self) -> u64 {
        self.vec.iter().fold(0, |acc, curr| curr.apply(&acc))
    }
}

pub struct DayFiveSolution;

impl DayFiveSolution {
    fn parse_instructions(&self, input: &String) -> Vec<Instruction> {
        input
            .trim_start_matches('[')
            .trim_end_matches(']')
            .split("] [")
            .map(|s| Instruction::parse(s))
            .collect()
    }
}

impl DaySolution for DayFiveSolution {
    fn solve_part_one(&self, input: &String) -> u64 {
        let all_instructions = self.parse_instructions(input);
        let mut variations: Vec<_> = all_instructions.iter().map(|i| Recipe::new(*i)).collect();
        for min_size in 1..3 {
            let new_variations = variations
                .iter()
                .filter(|r| r.len() <= min_size)
                .flat_map(|r| {
                    all_instructions
                        .iter()
                        .map(|i| r.branch(*i))
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>();
            variations = new_variations;
        }
        variations
            .iter()
            .map(Recipe::execute)
            .collect::<HashSet<_>>()
            .iter()
            .sum()
    }

    fn solve_part_two(&self, input: &String) -> u64 {
        let all_instructions = self.parse_instructions(input);
        let mut numbers: HashSet<u64> = HashSet::new();
        loop {
            let mut added = false;
            let new_numbers = numbers
                .iter()
                .copied()
                .flat_map(|n| {
                    all_instructions
                        .iter()
                        .filter_map(|i| Some(i.apply(&n)).filter(|r| r <= &9999))
                        .collect::<HashSet<_>>()
                })
                .collect::<HashSet<_>>();
            for x in new_numbers {
                let entry_added = numbers.insert(x);
                if entry_added {
                    added = true;
                }
            }
            if !added {
                break;
            }
        }
        numbers.into_iter().sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_part_one() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let result = DayFiveSolution.solve_part_one(&input.to_string());
        assert_eq!(result, 4268);
    }

    #[test]
    fn solves_part_two() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let result = DayFiveSolution.solve_part_two(&input.to_string());
        assert_eq!(result, 35332647);
    }
}
