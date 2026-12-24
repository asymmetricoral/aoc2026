pub fn solve(input: &str) {
    println!("  Part 1: {}", part1(input));
    println!("  Part 2: {}", part2(input));
}

fn part1(input: &str) -> String {
    unimplemented!()
}

fn part2(input: &str) -> String {
    unimplemented!()
}

#[cfg(test)]
mod tests {
    use super::*;
    const SAMPLE: &str = include_str!("../inputs/day06_test.txt");

    #[test]
    fn part1_passes() {
        let result = "6";
        assert_eq!(result, part1(SAMPLE))
    }

    #[test]
    fn part2_passes() {
        unimplemented!()
    }
}
