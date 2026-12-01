use std::collections::HashMap;

pub fn solve(input: &str) {
    let frequency_vec = generate_frequency_vec(input);
    println!("  Part 1: {}", part1_from_freq(&frequency_vec));
    println!("  Part 2: {}", part2_from_freq(&frequency_vec));
}

fn part1_from_freq(frequency_vec: &Vec<&str>) -> String {
        frequency_vec.iter()
        .take(3)
        .fold(1, |acc, item| acc * item.parse::<i32>().unwrap())
        .to_string()
}

fn part2_from_freq(frequency_vec: &Vec<&str>) -> String {
        frequency_vec.iter()
        .rev()
        .take(3)
        .fold(1, |acc, item| acc * item.parse::<i32>().unwrap())
        .to_string()
}

fn generate_frequency_vec(input: &str) -> Vec<&str> {
    let frequency_map: HashMap<&str, i32> =
        input.lines().fold(HashMap::new(), |mut map, number| {
            *map.entry(number).or_insert(0) += 1;
            map
        });
    let mut vec: Vec<&str> = frequency_map.keys().copied().collect();
    vec.sort_by(|num1, num2| {
        frequency_map
            .get(num2)
            .unwrap()
            .cmp(frequency_map.get(num1).unwrap())
    });
    vec
}

#[cfg(test)]
mod tests {
    use super::*;
    const SAMPLE: &str = include_str!("../inputs/day01_test.txt");

    #[test]
    fn part1_passes() {
        let result = "186276";
        let frequency_vec = generate_frequency_vec(SAMPLE);
        assert_eq!(result, part1_from_freq(&frequency_vec))
    }

    #[test]
    fn part2_passes() {
        let result = "193050";
        let frequency_vec = generate_frequency_vec(SAMPLE);
        assert_eq!(result, part2_from_freq(&frequency_vec))
    }
}
