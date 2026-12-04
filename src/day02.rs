use std::collections::HashMap;
use strum::IntoEnumIterator;
use crate::colour::Colour;

pub fn solve(input: &str) {
    println!("  Part 1: {}", part1(input));
    println!("  Part 2: {}", part2(input));
}

fn part1(input: &str) -> String {
    input
        .trim()
        .chars()
        .map(|c| Colour::try_from(c).unwrap())
        .fold(
            (0, Colour::Red),
            |(acc_distance, current_waypoint), goal| {
                let next_waypoint = goal;
                (
                    acc_distance + waypoint_distance(current_waypoint, next_waypoint),
                    next_waypoint,
                )
            },
        )
        .0
        .to_string()
}

fn part2(input: &str) -> String {
    let frequency_map: HashMap<Colour, i32> = input
        .trim()
        .chars()
        .map(|c| Colour::try_from(c).unwrap())
        .fold(HashMap::new(), |mut map, waypoint| {
            *map.entry(waypoint).or_insert(0) += 1;
            map
        });
    let mut current_waypoint = Colour::Red;
    let mut total_distance =
        frequency_map.get(&Colour::Red).copied().unwrap_or(0) * UNIQUE_WAYPOINTS;

    for w in Colour::iter().rev().take_while(|&w| w != Colour::Red) {
        if let Some(&count) = frequency_map.get(&w) {
            total_distance +=
                (count - 1) * UNIQUE_WAYPOINTS + waypoint_distance(current_waypoint, w);
            current_waypoint = w;
        }
    }
    total_distance.to_string()
}

const UNIQUE_WAYPOINTS: i32 = 6;

fn waypoint_distance(current_waypoint: Colour, desired_waypoint: Colour) -> i32 {
    let distance = (desired_waypoint as i32 - current_waypoint as i32).rem_euclid(UNIQUE_WAYPOINTS);
    if distance == 0 {
        UNIQUE_WAYPOINTS
    } else {
        distance
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_passes() {
        let result = "16";
        assert_eq!(result, part1("obbvb"))
    }

    #[test]
    fn part2_passes() {
        let result = "32";
        assert_eq!(result, part2("rybryb"))
    }
}
