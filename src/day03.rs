use std::collections::HashSet;

use array2d::Array2D;
use itertools::iproduct;

pub fn solve(input: &str) {
    println!("  Part 1: {}", part1(input));
    println!("  Part 2: {}", part2(input));
}

fn part1(input: &str) -> String {
    let matrix = create_matrix(input);

    (1..matrix.row_len())
        .map(|size| squares_of_size(size, &matrix))
        .sum::<usize>()
        .to_string()
}

fn part2(input: &str) -> String {
    let matrix = create_matrix(input);
    let n = matrix.row_len() as isize;

    let mut seen: HashSet<[(isize, isize); 4]> = HashSet::new();

    matrix
        .indices_row_major()
        .map(|coord| {
            iproduct!(0..n, 0..n)
                .filter(|(dr, dc)| !(*dr == 0 && *dc == 0))
                .filter(|dir_vector| is_corner_of_square(dir_vector, &coord, &matrix))
                .filter(|dir_vector| seen.insert(all_corners(coord, *dir_vector)))
                .count()
        })
        .sum::<usize>()
        .to_string()
}

fn squares_of_size(size: usize, matrix: &Array2D<char>) -> usize {
    matrix
        .indices_row_major()
        .filter(|coord| is_corner_of_square(&(0, size.try_into().unwrap()), coord, matrix))
        .count()
}

fn is_corner_of_square(
    (dr, dc): &(isize, isize),
    (row, col): &(usize, usize),
    matrix: &Array2D<char>,
) -> bool {
    let is_valid_corner = |r: isize, c: isize| -> bool {
        usize::try_from(r)
            .ok()
            .zip(usize::try_from(c).ok())
            .and_then(|(ur, uc)| matrix.get(ur, uc))
            == Some(&'#')
    };

    all_corners((*row, *col), (*dr, *dc))
        .iter()
        .all(|(x, y)| is_valid_corner(*x, *y))
}

fn all_corners((row, col): (usize, usize), (dr, dc): (isize, isize)) -> [(isize, isize); 4] {
    let r0 = row as isize;
    let c0 = col as isize;
    let mut corners = [
        (r0, c0),
        (r0 + dr, c0 + dc),
        (r0 + dr + dc, c0 + dc - dr),
        (r0 + dc, c0 - dr),
    ];
    corners.sort();
    corners
}

fn create_matrix(input: &str) -> Array2D<char> {
    let lines: Vec<&str> = input.lines().collect();
    let row_size = lines.len();
    let col_size = lines.first().map_or(0, |line| line.chars().count());

    // Just checking my preconditions make sense.
    assert_eq!(row_size, col_size);

    Array2D::from_iter_row_major(
        lines.iter().flat_map(|line| line.chars()),
        row_size,
        col_size,
    )
    .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    const SAMPLE: &str = include_str!("../inputs/day03_test.txt");

    #[test]
    fn part1_passes() {
        let result = "1";
        assert_eq!(result, part1(SAMPLE))
    }

    #[test]
    fn part2_passes() {
        let result = "5";
        assert_eq!(result, part2(SAMPLE))
    }
}
