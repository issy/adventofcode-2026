use clap::{Parser, Subcommand};
use solutions::{solve_day_part, DayPart};

#[derive(Debug, Parser)]
struct SolveArgs {
    day: u8,
    part: u8,
}

impl SolveArgs {
    fn validate(&self) {
        if !(0..=12).contains(&self.day) {
            panic!("Invalid day number {}", self.day)
        }
        if DayPart::from(self.part).is_none() {
            panic!("Invalid part number {}", self.part)
        }
    }
}

#[derive(Debug, Subcommand)]
enum AocCommand {
    Solve(SolveArgs)
}

#[derive(Debug, Parser)]
struct Cli {
    #[command(subcommand)]
    command: AocCommand
}

fn main() {
    let command = Cli::parse().command;

    match command {
        AocCommand::Solve(solve_args) => {
            solve_args.validate();
            let result = solve_day_part(solve_args.day, DayPart::from(solve_args.part).unwrap());
            println!("Result: {}", result.map(|a| a.to_string()).unwrap_or("No result".to_string()));
        }
    }
}
