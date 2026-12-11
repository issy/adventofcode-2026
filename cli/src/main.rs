use clap::{Parser, Subcommand};
use solutions::{DayPart, get_solver_for_part};
use std::hint::black_box;
use std::ops::Add;
use std::time::{Duration, Instant};

fn validate_day_part_args(day_number: u8, part_number: u8) {
    if !(0..=12).contains(&day_number) {
        panic!("Invalid day number {}", day_number)
    }
    if DayPart::from(part_number).is_none() {
        panic!("Invalid part number {}", part_number)
    }
}

#[derive(Debug, Parser)]
struct SolveArgs {
    day: u8,
    part: u8,
    test: Option<bool>,
}

impl SolveArgs {
    fn validate(&self) {
        validate_day_part_args(self.day, self.part);
    }
}

#[derive(Debug, Parser)]
struct BenchmarkArgs {
    day: u8,
    part: u8,
    #[arg(alias = "n", default_value = "1000")]
    iterations: u64,
}

impl BenchmarkArgs {
    fn validate(&self) {
        validate_day_part_args(self.day, self.part);
    }
}

#[derive(Debug, Subcommand)]
enum AocCommand {
    Solve(SolveArgs),
    Benchmark(BenchmarkArgs),
}

#[derive(Debug, Parser)]
struct Cli {
    #[command(subcommand)]
    command: AocCommand,
}

fn main() {
    let command = Cli::parse().command;

    match command {
        AocCommand::Solve(solve_args) => {
            solve_args.validate();
            let solver = get_solver_for_part(solve_args.day, DayPart::from(solve_args.part).unwrap(), solve_args.test.unwrap_or(false));
            let result = solver();
            println!("Result: {}", result);
        }
        AocCommand::Benchmark(benchmark_args) => {
            benchmark_args.validate();
            let solver = get_solver_for_part(
                benchmark_args.day,
                DayPart::from(benchmark_args.part).unwrap(),
                false
            );

            let mut times = vec![];
            for _ in 0..benchmark_args.iterations {
                let start = Instant::now();
                black_box(solver());
                let elapsed = start.elapsed();
                times.push(elapsed);
            }

            let min = times.iter().min().unwrap();
            let max = times.iter().max().unwrap();
            let elapsed = times.iter().fold(Duration::default(), |acc, curr| {
                acc.add(*curr)
            });
            let average_time_per_iteration = elapsed / benchmark_args.iterations as u32;

            println!("Iterations: {}", benchmark_args.iterations);
            println!("Min:        {:?}", min);
            println!("Max:        {:?}", max);
            println!("Average:    {:?}", average_time_per_iteration);
            println!("Total:      {:?}", elapsed);
        }
    }
}
