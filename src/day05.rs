use std::{collections::HashSet};

pub fn solve(input: &str) {
    println!("  Part 1: {}", part1(input));
    println!("  Part 2: {}", part2(input));
}

fn part1(input: &str) -> String {
    let mut seen = HashSet::new();
    reach(0, &mut seen, 3, &parse(input.trim()));
    seen.iter().sum::<i32>().to_string()
}

fn part2(input: &str) -> String {
    let mut seen: HashSet<i32> = [0].into_iter().collect();
    let mut previous_size = 0;
    while seen.len() > previous_size {
        previous_size = seen.len();
        let copied_seen = seen.iter().copied().collect::<Vec<_>>();
        for ele in copied_seen {
            reach(ele, &mut seen, 1, &parse(input.trim()));
        }
    }
    seen.iter().sum::<i32>().to_string()
}

fn reach(root: i32, seen: &mut HashSet<i32>, depth: i32, operations: &Vec<Operation>) {
    seen.insert(root);
    if depth == 0 {
        return;
    }

    operations
        .iter()
        .map(|op| perform(&op, root))
        .for_each(|val| reach(val, seen, depth - 1, operations));
}

fn perform(operation: &Operation, display: i32) -> i32 {
    let res = match operation {
        Operation::APPEND(v) => display * 10 + v,
        Operation::MUL(v) => display * v,
        Operation::DIV(v) => display / v,
        Operation::REPLACE(from, to) => replace(display, *from, *to),
        Operation::OCT => to_octal(display),
        Operation::BKSP => display / 10,
    };

    identity_if_exceeds_limit(display, res)
}

fn identity_if_exceeds_limit(v: i32, v_new: i32) -> i32 {
    if v_new > 9999 {
        return v;
    }
    v_new
}

fn to_octal(display: i32) -> i32 {
    format!("{display:o}").parse().unwrap()
}

fn replace(display: i32, from: i32, to: i32) -> i32 {
    display
        .to_string()
        .replace(&from.to_string(), &to.to_string())
        .parse()
        .unwrap()
}

enum Operation {
    APPEND(i32),
    MUL(i32),
    DIV(i32),
    REPLACE(i32, i32),
    OCT,
    BKSP,
}

fn parse_button(input: &str) -> Option<Operation> {
    use Operation::*;
    let input = input.strip_prefix('[')?.strip_suffix(']')?;
    match input {
        "bksp" => return Some(BKSP),
        "oct" => return Some(OCT),
        _ => {}
    }
    match input.chars().next()? {
        '/' => Some(DIV(input[1..].parse().ok()?)),
        '*' => Some(MUL(input[1..].parse().ok()?)),
        '0'..='9' => Some(match input.split_once("->") {
            None => APPEND(input.parse().ok()?),
            Some((left, right)) => REPLACE(left.parse().ok()?, right.parse().ok()?),
        }),
        _ => None,
    }
}

fn parse(input: &str) -> Vec<Operation> {
    input
        .split_whitespace()
        .map(parse_button)
        .collect::<Option<_>>()
        .expect("parsing failed")
}

#[cfg(test)]
mod tests {
    use super::*;
    const SAMPLE: &str = include_str!("../inputs/day05_test.txt");

    #[test]
    fn part1_passes() {
        let result = "4268";
        assert_eq!(result, part1(SAMPLE))
    }

    #[test]
    fn part2_passes() {
        let result = "35332647";
        assert_eq!(result, part2(SAMPLE))
    }
}
