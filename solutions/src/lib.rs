use crate::day_1::DayOneSolution;
use std::fs;

mod day_1;

pub trait DaySolution: Sized {
    fn solve_part_one(&self, input: String) -> u64;
    fn solve_part_two(&self, input: String) -> u64;
}

pub enum DayPart {
    One,
    Two,
}

impl DayPart {
    pub fn from(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::One),
            2 => Some(Self::Two),
            _ => None,
        }
    }
}

fn solve_part<S: DaySolution>(solver: S, part: DayPart, input: String) -> u64 {
    match part {
        DayPart::One => solver.solve_part_one(input),
        DayPart::Two => solver.solve_part_two(input),
    }
}

enum Registry {
    DayOne(DayOneSolution),
}

impl Registry {
    fn from_day_number(day_number: u8) -> Option<Self> {
        match day_number {
            1 => Some(Registry::DayOne(DayOneSolution)),
            _ => None,
        }
    }
}

impl DaySolution for Registry {
    fn solve_part_one(&self, input: String) -> u64 {
        match self {
            Registry::DayOne(solver) => solver.solve_part_one(input),
        }
    }

    fn solve_part_two(&self, input: String) -> u64 {
        match self {
            Registry::DayOne(solver) => solver.solve_part_two(input),
        }
    }
}

fn get_solver(day_number: u8) -> Option<Registry> {
    Registry::from_day_number(day_number)
}

fn get_input_for_day(day_number: u8) -> Option<String> {
    fs::read_to_string(format!("inputs/day_{}.txt", day_number)).ok()
}

pub fn solve_day_part(day_number: u8, day_part: DayPart) -> Option<u64> {
    let input = get_input_for_day(day_number).expect("Could not find day input");
    let solver = get_solver(day_number).expect("Could not find solver for day");
    Some(solve_part(solver, day_part, input))
}
