// Advent of Code 2026: https://adventofcode.com/2026 (Google Auth)
// Strict checking: run clippy or change VSCode from 'check' to 'clippy'
#![deny(clippy::all)]
#![warn(clippy::pedantic)]
#![warn(clippy::cargo)]

mod solutions;
use std::io::{BufRead, BufReader};

trait Solve {
    fn p1(&mut self) -> i64;
    fn p2(&mut self) -> i64;
}

fn main() {
    let start = std::time::Instant::now();
    for day in 1..=7 {
        // Production data is: input/01.txt
        run_problem(day, &format!("input/{:0>2}.txt", day.to_string()));
    }
    println!("Total elapsed time:    {:>9.3?}", start.elapsed());
}

fn run_problem(day: i32, filename: &str) {
    let mut now = std::time::Instant::now();
    let data = load_file(filename);

    // Create the solver for the day, load and prepare the &data
    let mut s: Box<dyn Solve> = match day {
        1 => Box::new(solutions::day01::Problem::new(&data)),
        2 => Box::new(solutions::day02::Problem::new(&data)),
        3 => Box::new(solutions::day03::Problem::new(&data)),
        4 => Box::new(solutions::day04::Problem::new(&data)),
        5 => Box::new(solutions::day05::Problem::new(&data)),
        6 => Box::new(solutions::day06::Problem::new(&data)),
        7 => Box::new(solutions::day07::Problem::new(&data)),
        // 8 => Box::new(solutions::day08::Problem::new(&data)),
        // 9 => Box::new(solutions::day09::Problem::new(&data)),
        // 10 => Box::new(solutions::day10::Problem::new(&data)),
        // 11 => Box::new(solutions::day11::Problem::new(&data)),
        // 12 => Box::new(solutions::day12::Problem::new(&data)),
        _ => panic!("Day {day} not implemented"),
    };
    println!("{day:0>2}: load/parse      in {:>9.3?}", now.elapsed());

    // Solve each part for the day
    now = std::time::Instant::now();
    println!(" 1: {:15} in {:>9.3?}", s.p1(), now.elapsed());
    now = std::time::Instant::now();
    println!(" 2: {:15} in {:>9.3?}", s.p2(), now.elapsed());
}

/// Read a file into a vector of Strings
fn load_file(filename: &str) -> Vec<String> {
    let buf = BufReader::new(std::fs::File::open(filename).unwrap());
    buf.lines().map(std::result::Result::unwrap).collect()
}
