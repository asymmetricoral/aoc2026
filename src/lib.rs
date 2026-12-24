pub mod day01;
pub mod day02;
pub mod day03;
pub mod graph;
pub mod day04;
pub mod colour;
pub mod day05;
pub mod day06;

pub fn read_input(day: u8) -> String {
    let path = format!("inputs/day{:02}.txt", day);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read {path}: {e}"))
}