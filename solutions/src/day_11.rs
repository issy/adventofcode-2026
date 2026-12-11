use crate::DaySolution;

pub struct DayElevenSolution;

impl DaySolution for DayElevenSolution {
    fn solve_part_one(&self, input: &String) -> u64 {
        todo!()
    }

    fn solve_part_two(&self, input: &String) -> u64 {
        todo!()
    }
}

#[cfg(test)]
mod day_11_tests {
    use super::*;

    #[test]
    fn solves_part_one() {
        let input = "";
        let result = DayElevenSolution.solve_part_one(&input.to_string());
        assert_eq!(result, 3545);
    }
}
