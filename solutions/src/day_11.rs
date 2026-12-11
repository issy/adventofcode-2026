use std::ops::Neg;
use crate::DaySolution;

enum Condition {
    AccLessThan(i64),
    AccGreaterThan(i64),
}

impl Condition {
    fn parse(input: String) -> Option<Self> {
        if input.starts_with("acc > ") {
            let trimmed = input.trim_start_matches("acc > ");
            let parsed = trimmed.parse::<i64>().ok()?;
            Some(Self::AccGreaterThan(parsed))
        } else if input.starts_with("acc < ") {
            let trimmed = input.trim_start_matches("acc < ");
            let parsed = trimmed.parse::<i64>().ok()?;
            Some(Self::AccLessThan(parsed))
        } else {
            None
        }
    }

    fn check(&self, acc: i64) -> bool {
        match self {
            Condition::AccLessThan(x) => &acc < x,
            Condition::AccGreaterThan(x) => &acc > x,
        }
    }
}

enum BaseInstruction {
    AccAdd(i64),
    AccSub(i64),
}

impl BaseInstruction {
    fn parse(input: String) -> Option<Self> {
        if input.starts_with("acc + ") {
            let trimmed = input.trim_start_matches("acc + ");
            let parsed = trimmed.parse::<i64>().ok()?;
            Some(Self::AccAdd(parsed))
        } else if input.ends_with(" - acc") {
            let trimmed = input.trim_end_matches(" - acc");
            let parsed = trimmed.parse::<i64>().ok()?;
            Some(Self::AccSub(parsed))
        } else {
            None
        }
    }

    fn execute(&self, acc: i64) -> i64 {
        match self {
            BaseInstruction::AccAdd(x) => x + acc,
            BaseInstruction::AccSub(x) => x - acc,
        }
    }
}

enum Instruction {
    Simple(BaseInstruction),
    Conditional(BaseInstruction, Condition),
}

impl Instruction {
    fn parse(line: String) -> Option<Self> {
        let trimmed = line.trim_start_matches("acc = ");
        let split = trimmed.split(" if ").collect::<Vec<_>>();
        let base_instruction = BaseInstruction::parse(split[0].to_string())?;
        if split.len() == 1 {
            Some(Self::Simple(base_instruction))
        } else {
            let condition = Condition::parse(split[1].to_string())?;
            Some(Self::Conditional(base_instruction, condition))
        }
    }

    fn execute(&self, acc: i64) -> i64 {
        match self {
            Instruction::Simple(instruction) => instruction.execute(acc),
            Instruction::Conditional(instruction, condition) => if condition.check(acc) { instruction.execute(acc) } else { acc }
        }
    }
}

pub struct DayElevenSolution;

impl DaySolution<i64> for DayElevenSolution {
    fn solve_part_one(&self, input: &String) -> i64 {
        let instructions = input.lines().map(|line| Instruction::parse(line.to_string()).unwrap()).collect::<Vec<_>>();
        instructions.iter().fold(2026, |acc, instruction| instruction.execute(acc))
    }

    fn solve_part_two(&self, input: &String) -> i64 {
        let instructions = input.lines().map(|line| Instruction::parse(line.to_string()).unwrap()).collect::<Vec<_>>();
        (0i64..).into_iter().flat_map(|d| vec![d.neg(), d]).filter(|&d| {
            let result = instructions.iter().fold(d, |acc, instruction| instruction.execute(acc));
            result == 2026
        }).count() as i64
    }
}

#[cfg(test)]
mod day_11_tests {
    use utils::test::require_test_input;
    use super::*;

    #[test]
    fn solves_part_one() {
        let input = require_test_input(11);
        let result = DayElevenSolution.solve_part_one(&input.to_string());
        assert_eq!(result, 3545);
    }

    #[test]
    fn solves_part_two() {
        let input = require_test_input(11);
        let result = DayElevenSolution.solve_part_two(&input.to_string());
        assert_eq!(result, 40);
    }
}
