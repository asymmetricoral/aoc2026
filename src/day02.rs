use std::collections::HashMap;
use strum::IntoEnumIterator;
use strum_macros::EnumIter;

pub fn solve(input: &str) {
    println!("  Part 1: {}", part1(input));
    println!("  Part 2: {}", part2(input));
}

fn part1(input: &str) -> String {
    input
        .trim()
        .chars()
        .map(char_to_waypoint)
        .fold(
            (0, Waypoint::Red),
            |(acc_distance, current_waypoint), goal| {
                let next_waypoint = goal.unwrap();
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
    let frequency_map: HashMap<Waypoint, i32> =
        input
            .trim()
            .chars()
            .map(char_to_waypoint)
            .fold(HashMap::new(), |mut map, waypoint| {
                *map.entry(waypoint.unwrap()).or_insert(0) += 1;
                map
            });
    let mut current_waypoint = Waypoint::Red;
    let mut total_distance =
        frequency_map.get(&Waypoint::Red).copied().unwrap_or(0) * UNIQUE_WAYPOINTS;

    for w in Waypoint::iter().rev().take_while(|&w| w != Waypoint::Red) {
        if let Some(&count) = frequency_map.get(&w) {
            total_distance += (count - 1) * UNIQUE_WAYPOINTS;
            total_distance += waypoint_distance(current_waypoint, w);
            current_waypoint = w;
        }
    }
    total_distance.to_string()
}

const UNIQUE_WAYPOINTS: i32 = 6;

#[repr(i32)]
#[derive(Copy, Clone, PartialEq, Eq, Hash, EnumIter)]
enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

fn char_to_waypoint(c: char) -> Result<Waypoint, String> {
    Ok(match c {
        'r' => Waypoint::Red,
        'o' => Waypoint::Orange,
        'y' => Waypoint::Yellow,
        'g' => Waypoint::Green,
        'b' => Waypoint::Blue,
        'v' => Waypoint::Violet,
        _ => return Err(format!("Illegal input: {}", c)),
    })
}

fn waypoint_distance(current_waypoint: Waypoint, desired_waypoint: Waypoint) -> i32 {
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
