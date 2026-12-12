use itertools::Itertools;

pub fn part1(input: &str) -> String {
    let regions: Vec<Region> = input.trim().split("\n\n").map(parse_region).collect();
    regions
        .iter()
        .map(get_fewest_instructions_for_region)
        .product::<usize>()
        .to_string()
}

pub fn part2(input: &str) -> String {
    let regions: Vec<Region> = input.trim().split("\n\n").map(parse_region).collect();
    for region in regions {
        let robot_start_positions = get_positions(&region, '@');
        let shelter_positions = get_positions(&region, 'S');
        let broadcast_instructions =
            get_num_instructions_broadcast(&region, robot_start_positions, shelter_positions);
        dbg!(&broadcast_instructions);
    }
    todo!("part 2")
}

type Region = Vec<Vec<char>>;

fn parse_region(input: &str) -> Region {
    input.split("\n").map(|row| row.chars().collect()).collect()
}

fn get_fewest_instructions_for_region(region: &Region) -> usize {
    let robot_start_positions = get_positions(region, '@');
    let shelter_positions = get_positions(region, 'S');

    // for each robot_start_position + shelter position combo calculate the shortest path
    let paths = robot_start_positions
        .iter()
        .cartesian_product(shelter_positions.iter())
        .map(|(robot, shelter)| (robot, get_num_instructions(region, *robot, *shelter)))
        .collect::<Vec<_>>();

    let possible_paths = paths
        .iter()
        .filter(|(_, path_length)| path_length.is_some())
        .map(|(robot, path_length)| (robot, path_length.unwrap()))
        .collect::<Vec<_>>();

    let shortest_paths_per_robot: Vec<_> = robot_start_positions
        .iter()
        .map(|start_pos| {
            possible_paths
                .iter()
                .filter(|(pos, _)| **pos == start_pos)
                .min_by_key(|(_, path_length)| *path_length)
                .unwrap()
        })
        .collect();
    shortest_paths_per_robot.iter().map(|(_, l)| l).sum()
}

fn get_positions(region: &Region, thing: char) -> Vec<(usize, usize)> {
    let mut thing_positions = vec![];
    for x in 0..region[0].len() {
        for (y, _) in region.iter().enumerate() {
            if region[y][x] == thing {
                thing_positions.push((x, y));
            }
        }
    }
    thing_positions
}

fn get_num_instructions(
    region: &Region,
    from: (usize, usize),
    to: (usize, usize),
) -> Option<usize> {
    pathfinding::directed::bfs::bfs(
        &from,
        |p| {
            // pathfinding has a cardinal direction helper, nice
            pathfinding::matrix::directions::DIRECTIONS_4
                .iter()
                .map(|(dx, dy)| (p.0 as isize + dx, p.1 as isize + dy))
                // bounds check
                .filter(|(x, y)| *x > 0 && *y > 0)
                .filter(|(x, y)| *x < region[0].len() as isize && *y < region.len() as isize)
                // convert to usize
                .map(|(x, y)| (x as usize, y as usize))
                // check if traversable
                .filter(|(x, y)| ['.', 'S'].contains(&region[*y][*x]))
                .collect::<Vec<_>>()
        },
        |p| *p == to,
    )
    .map(|v| v.len() - 1)
}

fn get_num_instructions_broadcast(
    region: &Region,
    from: Vec<(usize, usize)>,
    to: Vec<(usize, usize)>,
) -> Option<usize> {
    pathfinding::directed::bfs::bfs(
        &from,
        |p| {
            // pathfinding has a cardinal direction helper, nice
            let mut directions = vec![(0, 0)];
            directions.extend(pathfinding::matrix::directions::DIRECTIONS_4);
            directions
                .iter()
                .map(|(dx, dy)| {
                    p.iter()
                        .map(|pp| (pp.0 as isize + dx, pp.1 as isize + dy))
                        .filter(|(x, y)| *x > 0 && *y > 0)
                        .filter(|(x, y)| {
                            *x < region[0].len() as isize && *y < region.len() as isize
                        })
                        // convert to usize
                        .map(|(x, y)| (x as usize, y as usize))
                        // check if traversable
                        .filter(|(x, y)| ['.', 'S'].contains(&region[*y][*x]))
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>()
        },
        |p| *p == to,
    )
    .map(|v| v.len() - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = r#"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################"#;

        let expected = r#"48384"#;

        let result = part1(input);
        assert_eq!(result, expected);
    }

    #[test]
    fn test_part2() {
        let input = r#""#;

        let expected = r#""#;

        let result = part2(input);
        assert_eq!(result, expected);
    }
}
