use itertools::Itertools;

pub fn solve(input: &str) {
    println!("  Part 1: {}", part1(input));
    println!("  Part 2: {}", part2(input));
}

fn part1(input: &str) -> String {
    find_least_instructions(&input.trim())
}

fn part2(input: &str) -> String {
    find_least_instructions(&input.trim().replace(['\r', '\n'], ""))
}

fn find_least_instructions(barcode: &str) -> String {
    barcode
        .lines()
        .map(|line| {
            (1..barcode.len())
                .find_or_first(|i| test_periodicity(line, *i))
                .unwrap()
        })
        .sum::<usize>()
        .to_string()
}

#[repr(i32)]
#[derive(Copy, Clone, PartialEq, Eq)]
enum Colour {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl TryFrom<char> for Colour {
    type Error = char;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'r' => Ok(Colour::Red),
            'o' => Ok(Colour::Orange),
            'y' => Ok(Colour::Yellow),
            'g' => Ok(Colour::Green),
            'b' => Ok(Colour::Blue),
            'v' => Ok(Colour::Violet),
            _ => Err(c),
        }
    }
}

fn test_periodicity(barcode: &str, period: usize) -> bool {
    let mut v: Vec<Option<Colour>> = vec![None; period];
    barcode
        .chars()
        .map(|c| Colour::try_from(c).ok())
        .enumerate()
        .all(|(i, clr)| {
            let slot = &mut v[i % period];
            match (clr, *slot) {
                (Some(c), None) => {
                    *slot = Some(c);
                    true
                }
                (Some(c), Some(expected)) => c == expected,
                _ => true,
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    const SAMPLE: &str = include_str!("../inputs/day04_test.txt");

    #[test]
    fn part1_passes() {
        let result = "16";
        assert_eq!(result, part1(SAMPLE))
    }

    #[test]
    fn part2_passes() {
        let result = "16";
        assert_eq!(result, part1(SAMPLE))
    }
}
