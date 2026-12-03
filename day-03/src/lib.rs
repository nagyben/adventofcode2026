type Grid = Vec<Vec<char>>;

pub fn part1(input: &str) -> String {
    count_squares(input, fixed_kernel)
}

pub fn part2(input: &str) -> String {
    count_squares(input, rotated_kernel)
}

fn count_squares<F>(input: &str, kernel: F) -> String
where
    F: Fn(&Grid, usize, usize, usize) -> usize,
{
    let grid: Grid = input
        .trim()
        .split("\n")
        .map(|row| row.chars().collect())
        .collect();

    // the maximum size of the square is the width of the grid (assuming the grid is also square)
    let kernels = 1..grid.len();
    let mut total_squares = 0;
    for k in kernels {
        // max is the top-left corner of the square
        // its position depends on the size of the kernel
        // since it's a square grid, we don't need two points for it
        let max = grid.len() - k;

        for y in 0..max {
            for x in 0..max {
                total_squares += kernel(&grid, x, y, k);
            }
        }
    }
    total_squares.to_string()
}

fn fixed_kernel(grid: &Grid, x: usize, y: usize, size: usize) -> usize {
    let corners = [(x, y), (x + size, y), (x, y + size), (x + size, y + size)];
    corners.iter().all(|(x, y)| grid[*x][*y] == '#') as usize
}

fn rotated_kernel(grid: &Grid, x: usize, y: usize, size: usize) -> usize {
    // the number of rotations for each square is equal to its side length
    let rotations = 0..size as i32;
    let mut valid_corners = vec![];
    for r in rotations {
        let candidate_corners = [
            (x as i32 + r, y as i32),                   // top left moves right
            ((x + size) as i32, y as i32 + r),          // top right moves down
            (x as i32, (y + size) as i32 - r),          // bottom left moves up
            ((x + size) as i32 - r, (y + size) as i32), // bottom right moves left
        ];
        // check all points are still within bounds
        if candidate_corners
            .iter()
            .all(|(x, y)| *x >= 0 && *y >= 0 && *x < grid.len() as i32 && *y < grid.len() as i32)
        {
            valid_corners.push(candidate_corners);
        } else {
            println!("invalid corner");
        }
    }

    valid_corners.iter().fold(0, |acc, corners| {
        //debug_print(grid, corners);
        acc + corners
            .iter()
            .all(|(x, y)| grid[*y as usize][*x as usize] == '#') as usize
    })
}

fn debug_print(grid: &Grid, corners: &[(i32, i32); 4]) {
    let mut tmp_grid = (0..grid.len())
        .map(|_| vec!['.'; grid.len()])
        .collect::<Vec<_>>();
    for ((x, y), d) in corners.iter().zip(vec!['1', '2', '3', '4']) {
        tmp_grid[*y as usize][*x as usize] = d;
    }
    tmp_grid
        .iter()
        .for_each(|row| println!("{}", row.iter().collect::<String>()));
    println!("-------------");
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[rstest]
    #[case(
        r"
#...#
.....
.....
.....
#...#
",
        1
    )]
    #[case(
        r"

.#..#
.....
.....
.#..#
.....
",
        1
    )]
    #[case(
        r"
.....
.....
.##..
.##..
.....
",
        1
    )]
    #[case(
        r"
#..#
.##.
.##.
#..#
",
        2
    )]
    #[case(
        r"
#...#
.....
..#.#
.....
#.#.#
",
        2
    )]
    #[case(
        r"
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
",
        2
    )]
    #[case(
        r"
.##..
.##.#
.....
#.##.
..##.
",
        2
    )]
    #[case(
        r"
#.#.#
.....
#.#.#
.....
#.#.#
",
        5
    )]
    #[case(
        r"
#####
#####
#####
#####
#####
",
        30
    )]
    fn test_part1(#[case] input: &str, #[case] expected: usize) {
        let result = part1(input);
        assert_eq!(result, expected.to_string());
    }

    #[rstest]
    #[case(
        r"
#...#
.....
.....
.....
#...#
",
        1
    )]
    #[case(
        r"
.#...
....#
.....
#....
...#.
",
        1
    )]
    #[case(
        r"
..#..
.....
#...#
.....
..#..
",
        1
    )]
    #[case(
        r"
....#..
.......
#......
.......
......#
.......
..#....
",
        1
    )]
    #[case(
        r"
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
",
        6
    )]
    #[case(
        r"
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
",
        6
    )]
    #[case(
        r"
#.###
.##.#
##.##
.#.#.
.##.#
",
        5
    )]
    #[case(
        r"
#######
#######
#######
#######
#######
#######
#######
",
        196
    )]
    fn test_part2(#[case] input: &str, #[case] expected: usize) {
        let result = part2(input);
        assert_eq!(result, expected.to_string());
    }
}
