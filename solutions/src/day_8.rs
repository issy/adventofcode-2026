use crate::DaySolution;

pub struct DayEightSolution;

impl DaySolution<String> for DayEightSolution {
    fn solve_part_one(&self, input: &String) -> String {
        todo!()
    }

    fn solve_part_two(&self, input: &String) -> String {
        todo!()
    }
}

#[cfg(test)]
mod day_8_tests {
    use super::*;

    #[test]
    fn solves_part_one() {
        let input = "Seed: abcde
Password start: 60
Password length: 8";
        let result = DayEightSolution.solve_part_one(&input.to_string());
        assert_eq!(result, "dceacbed");
    }
}
