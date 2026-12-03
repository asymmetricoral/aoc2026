use array2d::Array2D;

pub fn solve(input: &str) {
    println!("  Part 1: {}", part1(input));
    println!("  Part 2: {}", part2(input));
}

fn part1(input: &str) -> String {
    let lines: Vec<&str> = input.lines().collect();
    let row_size = lines.len();
    let col_size = lines.first().map_or(0, |line| line.chars().count());

    // Just checking my preconditions make sense.
    assert_eq!(row_size, col_size);

    let matrix = Array2D::from_iter_row_major(
        lines.iter().flat_map(|line| line.chars()),
        row_size,
        col_size,
    )
    .unwrap();

    (1..row_size)
        .map(|size| squares_of_size(size, &matrix))
        .sum::<usize>()
        .to_string()
}

fn part2(input: &str) -> String {
    unimplemented!()
}

fn squares_of_size(size: usize, matrix: &Array2D<char>) -> usize {
    matrix
        .indices_row_major()
        .filter(|coord| is_corner_of_square(size, coord, matrix))
        .count()
}

fn is_corner_of_square(size: usize, (row, col): &(usize, usize), matrix: &Array2D<char>) -> bool {
    let new_row_coord = row.saturating_add(size);
    let new_col_coord = col.saturating_add(size);

    matrix.get(*row, *col) == Some(&'#')
        && matrix.get(new_row_coord, *col) == Some(&'#')
        && matrix.get(*row, new_col_coord) == Some(&'#')
        && matrix.get(new_row_coord, new_col_coord) == Some(&'#')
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
        unimplemented!()
    }
}
