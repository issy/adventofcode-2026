use crate::DaySolution;

fn calculate_length_from_steps(start_length: usize, num_steps: usize) -> usize {
    start_length + (1..=(num_steps)).sum::<usize>()
}

fn calculate_steps_from_length(start_length: usize, desired_length: usize) -> usize {
    let mut curr = start_length;
    let mut step = 0;
    while curr < desired_length {
        step += 1;
        curr += step;
    }
    step
}

fn sequence(seed: String, word: String) -> Vec<usize> {
    word.chars().map(|c| seed.find(c).unwrap()).collect()
}

#[derive(Debug, Clone, Eq, PartialEq)]
struct Parameters {
    seed: String,
    start: usize,
    length: usize,
}

impl Parameters {
    fn required_length(&self) -> usize {
        self.start + self.length
    }

    fn range(&self) -> std::ops::Range<usize> {
        let start_index = self.start - 1;
        let high = start_index + self.length;
        start_index..high
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Password {
    word: String,
}

impl Password {
    fn new(seed: String) -> Self {
        Self { word: seed }
    }

    fn step(&self, step_size: usize) -> Option<Self> {
        let start = step_size - 1;
        let end = start + step_size;
        let range = start..end;
        self.word.get(range).map(|tail_forward| {
            let mut new_word = self.word.clone();
            tail_forward.chars().rev().for_each(|c| {
                new_word.push(c);
            });
            return Self::new(new_word);
        })
    }

    fn len(&self) -> usize {
        self.word.len()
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
        let mut password = Password::new(parameters.seed.clone());
        let mut step = 1;
        while password.len() < parameters.required_length() {
            password = password.step(step).unwrap();
            step += 1;
        }
        password.word.get(parameters.range()).unwrap().to_string()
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
        let required_steps =
            calculate_steps_from_length(parameters.seed.len(), parameters.required_length());

        let mut password = Password::new(parameters.seed.clone());
        let mut step = 1;
        while password.len() < parameters.required_length() {
            let percentage = (step as f32) / (required_steps as f32);
            println!("{}%", percentage);
            password = password.step(step).unwrap();
            step += 1;
        }
        password.word.get(parameters.range()).unwrap().to_string()
    }
}

#[cfg(test)]
mod day_8_tests {
    use super::*;

    #[test]
    fn password_algorithm() {
        assert_eq!(
            Password::new("abcde".to_string()).step(1).unwrap().word,
            "abcdea"
        );
        assert_eq!(
            Password::new("abcdea".to_string()).step(2).unwrap().word,
            "abcdeacb"
        );
        assert_eq!(
            Password::new("abcdeacb".to_string()).step(3).unwrap().word,
            "abcdeacbedc"
        );
        assert_eq!(
            Password::new("abcdeacbedc".to_string())
                .step(4)
                .unwrap()
                .word,
            "abcdeacbedccaed"
        );
        assert_eq!(
            Password::new("abcdeacbedccaed".to_string())
                .step(5)
                .unwrap()
                .word,
            "abcdeacbedccaedebcae"
        );
        assert_eq!(
            Password::new("abcdeacbedccaedebcae".to_string())
                .step(6)
                .unwrap()
                .word,
            "abcdeacbedccaedebcaecdebca"
        );
        assert_eq!(
            Password::new("abcdeacbedccaedebcaecdebca".to_string())
                .step(7)
                .unwrap()
                .word,
            "abcdeacbedccaedebcaecdebcaaccdebc"
        );
        assert_eq!(
            Password::new("abcdeacbedccaedebcaecdebcaaccdebc".to_string())
                .step(8)
                .unwrap()
                .word,
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb"
        );
        assert_eq!(
            Password::new("abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb".to_string())
                .step(9)
                .unwrap()
                .word,
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde"
        );
        assert_eq!(
            Password::new("abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde".to_string())
                .step(10)
                .unwrap()
                .word,
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd"
        );
        assert_eq!(
            Password::new(
                "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd".to_string()
            )
            .step(11)
            .unwrap()
            .word,
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc"
        );
    }

    #[test]
    fn can_calculate_length() {
        assert_eq!(calculate_length_from_steps(5, 1), 6);
        assert_eq!(calculate_length_from_steps(5, 4), 15);
    }

    #[test]
    fn can_calculate_steps() {
        assert_eq!(calculate_steps_from_length(5, 6), 1);
        assert_eq!(calculate_steps_from_length(5, 15), 4);
    }

    #[test]
    fn finds_sequence() {
        let start = "abcde";
        let word = "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc";
        assert_eq!(
            sequence(start.to_string(), word.to_string()),
            vec![
                0, 1, 2, 3, 4, 0, 2, 1, 4, 3, 2, 2, 0, 4, 3, 4, 1, 2, 0, 4, 2, 3, 4, 1, 2, 0, 0, 2,
                2, 3, 4, 1, 2, 3, 4, 0, 2, 2, 3, 4, 1, 1, 4, 3, 4, 0, 2, 2, 3, 4, 0, 2, 1, 4, 3, 4,
                0, 2, 2, 3, 2, 4, 0, 2, 1, 4, 3, 4, 0, 2, 2
            ]
        );
    }

    #[test]
    fn solves_part_one() {
        let input = "Seed: abcde
Password start: 60
Password length: 8";
        let result = DayEightSolution.solve_part_one(&input.to_string());
        assert_eq!(result, "dceacbed");
    }
}
