use crate::DaySolution;

fn calculate_step_by_index(size: usize, index: usize) -> usize {
    if index <= size {
        return index;
    }

    let offset = index - size;
    ((8 * offset - 7).isqrt() + 1) / 2
}

fn calculate_digit_at_index(size: usize, index: usize) -> usize {
    let mut position = index + 1;
    while position > size {
        let n = calculate_step_by_index(size, position);
        position = (n * (n + 3)) / 2 + size - position;
    }
    position - 1
}

#[derive(Debug, Clone, Eq, PartialEq)]
struct Parameters {
    seed: String,
    start: usize,
    length: usize,
}

impl Parameters {
    fn range(&self) -> std::ops::Range<usize> {
        let start_index = self.start - 1;
        let high = start_index + self.length;
        start_index..high
    }
}

pub struct DayEightSolution;

impl DayEightSolution {
    fn parse(&self, input: &String) -> Parameters {
        let lines = input.lines().collect::<Vec<_>>();
        assert_eq!(lines.len(), 3);
        let seed = {
            let line = lines[0];
            assert_eq!(line.starts_with("Seed: "), true);
            line.trim_start_matches("Seed: ")
        };
        let start = {
            let line = lines[1];
            assert_eq!(line.starts_with("Password start: "), true);
            line.trim_start_matches("Password start: ")
                .parse::<usize>()
                .unwrap()
        };
        let length = {
            let line = lines[2];
            assert_eq!(line.starts_with("Password length: "), true);
            line.trim_start_matches("Password length: ")
                .parse::<usize>()
                .unwrap()
        };
        Parameters {
            seed: seed.to_string(),
            start,
            length,
        }
    }
}

impl DaySolution<String> for DayEightSolution {
    fn solve_part_one(&self, input: &String) -> String {
        let parameters = self.parse(input);
        let chars = parameters.seed.chars().collect::<Vec<_>>();

        parameters
            .range()
            .map(|i| calculate_digit_at_index(parameters.seed.len(), i))
            .map(|i| chars.get(i).unwrap())
            .collect()
    }

    fn solve_part_two(&self, input: &String) -> String {
        let parameters = {
            let initial = self.parse(input);
            Parameters {
                seed: initial.seed,
                start: initial.start + 100000000000000,
                length: initial.length,
            }
        };
        let chars = parameters.seed.chars().collect::<Vec<_>>();

        parameters
            .range()
            .map(|i| calculate_digit_at_index(parameters.seed.len(), i))
            .map(|i| chars.get(i).unwrap())
            .collect()
    }
}

#[cfg(test)]
mod day_8_tests {
    use super::*;

    #[test]
    fn can_find_digit() {
        let size = 5;
        let n = 9;
        let result = calculate_digit_at_index(size, n);
        //                   V
        // 0 1 2 3 4 0 2 1 4 3 2 2 0 4 3 4 1 2 0 4 2 3 4 1 2 0
        //           1   2     3       4         5           6
        assert_eq!(result, 3);
    }

    #[test]
    fn solves_part_one_simple_example() {
        let input = "Seed: abcde
Password start: 5
Password length: 2";
        let result = DayEightSolution.solve_part_one(&input.to_string());
        assert_eq!(result, "ea");
    }

    #[test]
    fn solves_part_one() {
        let input = "Seed: abcde
Password start: 60
Password length: 8";
        let result = DayEightSolution.solve_part_one(&input.to_string());
        assert_eq!(result, "dceacbed");
    }

    #[test]
    fn solves_part_two() {
        let input = "Seed: abcde
Password start: 60
Password length: 8";
        let result = DayEightSolution.solve_part_two(&input.to_string());
        assert_eq!(result, "edebcaac");
    }
}
