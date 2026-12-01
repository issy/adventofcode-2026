use crate::DaySolution;
use std::collections::HashMap;

pub struct DayOneSolution;

impl DayOneSolution {
    fn parse_lines(&self, input: String) -> Vec<u64> {
        input
            .lines()
            .map(|line| line.parse::<u64>().unwrap())
            .collect::<Vec<_>>()
    }

    fn count_ids(&self, ids: Vec<u64>) -> HashMap<u64, u64> {
        let mut id_counts = HashMap::<u64, u64>::new();
        ids.into_iter().for_each(|id| {
            let count = id_counts.get(&id).unwrap_or(&0);
            id_counts.insert(id, count + 1);
        });
        id_counts
    }

    // Ascending order by default
    fn sorted_ids(&self, id_counts: HashMap<u64, u64>) -> Vec<u64> {
        let mut entries = id_counts.into_iter().collect::<Vec<_>>();
        entries.sort_by(|(_, a), (_, b)| a.cmp(b));
        entries.into_iter().map(|(key, _)| key).collect()
    }
}

impl DaySolution for DayOneSolution {
    fn solve_part_one(&self, input: String) -> Option<u64> {
        let ids = self.parse_lines(input);
        let id_counts = self.count_ids(ids);
        let sorted_ids = self.sorted_ids(id_counts);
        Some(sorted_ids.iter().rev().take(3).product::<u64>())
    }

    fn solve_part_two(&self, input: String) -> Option<u64> {
        let ids = self.parse_lines(input);
        let id_counts = self.count_ids(ids);
        let sorted_ids = self.sorted_ids(id_counts);
        Some(sorted_ids.iter().take(3).product::<u64>())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use utils::test_utils::require_test_input;

    #[test]
    fn solves_part_one() {
        let result = DayOneSolution.solve_part_one(require_test_input(1));
        assert_eq!(result.is_some(), true);
        assert_eq!(result.unwrap(), 186276);
    }

    #[test]
    fn solves_part_two() {
        let result = DayOneSolution.solve_part_two(require_test_input(1));
        assert_eq!(result.is_some(), true);
        assert_eq!(result.unwrap(), 193050);
    }
}
