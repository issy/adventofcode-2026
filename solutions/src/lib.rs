use crate::day_1::DayOneSolution;
use std::fs;

mod day_1;

pub trait DaySolution: Sized {
    fn solve_part_one(&self, input: String) -> Option<u64>;
    fn solve_part_two(&self, input: String) -> Option<u64>;
}

fn solve_part<S: DaySolution>(solver: S, part: u8, input: String) -> Option<u64> {
    match part {
        1 => solver.solve_part_one(input),
        2 => solver.solve_part_two(input),
        _ => None
    }
}

enum Registry {
    DayOne(DayOneSolution),
}

impl Registry {
    fn from_day_number(day_number: u8) -> Option<Self> {
        match day_number {
            1 => Some(Registry::DayOne(DayOneSolution)),
            _ => None
        }
    }
}

impl DaySolution for Registry {
    fn solve_part_one(&self, input: String) -> Option<u64> {
        match self {
            Registry::DayOne(solver) => solver.solve_part_one(input)
        }
    }

    fn solve_part_two(&self, input: String) -> Option<u64> {
        match self {
            Registry::DayOne(solver) => solver.solve_part_two(input)
        }
    }
}

fn get_solver(day_number: u8) -> Option<Registry> {
    Registry::from_day_number(day_number)
}

fn get_input_for_day(day_number: u8) -> Option<String> {
    fs::read_to_string(format!("inputs/day_{}.txt", day_number)).ok()
}

pub fn solve_day_part(day_number: u8, part_number: u8) -> Option<u64> {
    let input = get_input_for_day(day_number).expect("Could not find day input");
    let solver = get_solver(day_number).expect("Could not find solver for day");
    solve_part(solver, part_number, input)
}
