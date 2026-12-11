use crate::day_1::DayOneSolution;
use crate::day_2::DayTwoSolution;
use crate::day_3::DayThreeSolution;
use crate::day_4::DayFourSolution;
use crate::day_5::DayFiveSolution;
use crate::day_7::DaySevenSolution;
use crate::day_8::DayEightSolution;
use crate::day_9::DayNineSolution;
use crate::day_10::DayTenSolution;
use std::fs;
use utils::test::require_test_input;
use crate::day_11::DayElevenSolution;

mod day_1;
mod day_10;
mod day_2;
mod day_3;
mod day_4;
mod day_5;
mod day_7;
mod day_8;
mod day_9;
mod day_11;

pub trait DaySolution<T = u64> {
    fn solve_part_one(&self, input: &String) -> T;
    fn solve_part_two(&self, input: &String) -> T;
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

enum Registry {
    DayOne(DayOneSolution),
    DayTwo(DayTwoSolution),
    DayThree(DayThreeSolution),
    DayFour(DayFourSolution),
    DayFive(DayFiveSolution),
    DaySeven(DaySevenSolution),
    DayEight(DayEightSolution),
    DayNine(DayNineSolution),
    DayTen(DayTenSolution),
    DayEleven(DayElevenSolution),
}

impl Registry {
    fn from_day_number(day_number: u8) -> Option<Self> {
        match day_number {
            1 => Some(Registry::DayOne(DayOneSolution)),
            2 => Some(Registry::DayTwo(DayTwoSolution)),
            3 => Some(Registry::DayThree(DayThreeSolution)),
            4 => Some(Registry::DayFour(DayFourSolution)),
            5 => Some(Registry::DayFive(DayFiveSolution)),
            7 => Some(Registry::DaySeven(DaySevenSolution)),
            8 => Some(Registry::DayEight(DayEightSolution)),
            9 => Some(Registry::DayNine(DayNineSolution)),
            10 => Some(Registry::DayTen(DayTenSolution)),
            11 => Some(Registry::DayEleven(DayElevenSolution)),
            _ => None,
        }
    }
}

impl DaySolution<String> for Registry {
    fn solve_part_one(&self, input: &String) -> String {
        match self {
            Registry::DayOne(solver) => solver.solve_part_one(input).to_string(),
            Registry::DayTwo(solver) => solver.solve_part_one(input).to_string(),
            Registry::DayThree(solver) => solver.solve_part_one(input).to_string(),
            Registry::DayFour(solver) => solver.solve_part_one(input).to_string(),
            Registry::DayFive(solver) => solver.solve_part_one(input).to_string(),
            Registry::DaySeven(solver) => solver.solve_part_one(input).to_string(),
            Registry::DayEight(solver) => solver.solve_part_one(input).to_string(),
            Registry::DayNine(solver) => solver.solve_part_one(input).to_string(),
            Registry::DayTen(solver) => solver.solve_part_one(input).to_string(),
            Registry::DayEleven(solver) => solver.solve_part_one(input).to_string(),
        }
    }

    fn solve_part_two(&self, input: &String) -> String {
        match self {
            Registry::DayOne(solver) => solver.solve_part_two(input).to_string(),
            Registry::DayTwo(solver) => solver.solve_part_two(input).to_string(),
            Registry::DayThree(solver) => solver.solve_part_two(input).to_string(),
            Registry::DayFour(solver) => solver.solve_part_two(input).to_string(),
            Registry::DayFive(solver) => solver.solve_part_two(input).to_string(),
            Registry::DaySeven(solver) => solver.solve_part_two(input).to_string(),
            Registry::DayEight(solver) => solver.solve_part_two(input).to_string(),
            Registry::DayNine(solver) => solver.solve_part_two(input).to_string(),
            Registry::DayTen(solver) => solver.solve_part_two(input).to_string(),
            Registry::DayEleven(solver) => solver.solve_part_two(input).to_string(),
        }
    }
}

fn get_input_for_day(day_number: u8) -> Option<String> {
    fs::read_to_string(format!("inputs/day_{}.txt", day_number)).ok()
}

fn get_solver(day_number: u8) -> Option<Registry> {
    Registry::from_day_number(day_number)
}

pub fn get_solver_for_part(
    day_number: u8,
    day_part: DayPart,
    use_test_input: bool,
) -> Box<dyn Fn() -> String> {
    let solver = get_solver(day_number).expect("Could not find solver for day");
    let input = if use_test_input {
        require_test_input(day_number)
    } else {
        get_input_for_day(day_number).expect("Could not find day input")
    };
    match day_part {
        DayPart::One => Box::new(move || solver.solve_part_one(&input)),
        DayPart::Two => Box::new(move || solver.solve_part_two(&input)),
    }
}
