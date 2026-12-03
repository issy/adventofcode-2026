use crate::DaySolution;
use std::collections::HashMap;
use tap::Tap;
use utils::count_frequency;

pub struct DayOneSolution;

impl DayOneSolution {
    fn parse_lines(&self, input: &String) -> Vec<u64> {
        input
            .lines()
            .map(|line| line.parse::<u64>().unwrap())
            .collect::<Vec<_>>()
    }

    // Ascending order by default
    fn sorted_ids(&self, id_counts: HashMap<u64, u64>) -> Vec<u64> {
        id_counts
            .into_iter()
            .collect::<Vec<_>>()
            .tap_mut(|f| {
                f.sort_by(|(_, a), (_, b)| a.cmp(b));
            })
            .into_iter()
            .map(|(key, _)| key)
            .collect()
    }
}

impl DaySolution for DayOneSolution {
    fn solve_part_one(&self, input: &String) -> u64 {
        let ids = self.parse_lines(input);
        let id_counts = count_frequency(ids);
        let sorted_ids = self.sorted_ids(id_counts);
        sorted_ids.iter().rev().take(3).product::<u64>()
    }

    fn solve_part_two(&self, input: &String) -> u64 {
        let ids = self.parse_lines(input);
        let id_counts = count_frequency(ids);
        let sorted_ids = self.sorted_ids(id_counts);
        sorted_ids.iter().take(3).product::<u64>()
    }
}

#[cfg(test)]
mod day_1_tests {
    use super::*;
    use utils::test::require_test_input;

    #[test]
    fn solves_part_one() {
        let result = DayOneSolution.solve_part_one(&require_test_input(1));
        assert_eq!(result, 186276);
    }

    #[test]
    fn solves_part_two() {
        let result = DayOneSolution.solve_part_two(&require_test_input(1));
        assert_eq!(result, 193050);
    }
}
