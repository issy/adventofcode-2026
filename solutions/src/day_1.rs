use std::collections::HashMap;
use crate::DaySolution;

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
}

impl DaySolution for DayOneSolution {
    fn solve_part_one(&self, input: String) -> Option<u64> {
        let ids = self.parse_lines(input);
        let id_counts = self.count_ids(ids);
        let mut entries = id_counts.into_iter().collect::<Vec<_>>();
        entries.sort_by(|(_, a), (_, b)| a.cmp(b));
        entries.reverse();
        Some(entries.iter().take(3).map(|(key, _)| key).product::<u64>())
    }

    fn solve_part_two(&self, input: String) -> Option<u64> {
        let ids = self.parse_lines(input);
        let id_counts = self.count_ids(ids);
        let mut entries = id_counts.into_iter().collect::<Vec<_>>();
        entries.sort_by(|(_, a), (_, b)| a.cmp(b));
        Some(entries.iter().take(3).map(|(key, _)| key).product::<u64>())
    }
}
