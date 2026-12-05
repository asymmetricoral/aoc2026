use std::{env, time::Instant};

type Solver = fn(&str);
const SOLVERS: &[(u8, Solver)] = &[
    (1, aoc2026::day01::solve),
    (2, aoc2026::day02::solve),
    (3, aoc2026::day03::solve),
    (4, aoc2026::day04::solve),
    (5, aoc2026::day05::solve),
];

fn parse_day_arg() -> u8 {
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--day" {
            let val = args.next().expect("missing value after --day");
            return val.parse().expect("--day must be a number like 1");
        }
        if let Some(val) = arg.strip_prefix("--day=") {
            return val.parse().expect("--day must be a number like 1");
        }
    }
    panic!("usage: cargo run -- --day <number>");
}

fn main() {
    let day = parse_day_arg();
    let input = aoc2026::read_input(day);

    let start = Instant::now();
    match SOLVERS.iter().find(|(d, _)| *d == day) {
        Some((_, solve)) => solve(&input),
        None => eprintln!("Day {day} is not implemented yet"),
    }
    let elapsed = start.elapsed();
    println!("Done! Elapsed: {:.2?}.", elapsed);
}
