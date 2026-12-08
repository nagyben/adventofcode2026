use std::collections::{BTreeMap, HashSet};

use nom::{
    IResult, Parser, bytes::complete::tag, character::complete::digit1, combinator::map_res,
    multi::separated_list1, sequence::separated_pair,
};

pub fn part1(input: &str) -> String {
    let connections = parse(input.trim());
    let full_connections = fully_connected(connections);

    // The inner nodes are all the nodes with 4 connections
    let inner_nodes = full_connections
        .clone()
        .into_iter()
        .filter(|(_, neighbors)| neighbors.len() > 3)
        .map(|(k, _)| k)
        .collect::<Vec<u32>>();

    // bfs from every inner node to find the shortest path to a node with less than 4 connections
    inner_nodes
        .iter()
        .map(|node| {
            let shortest_path = pathfinding::directed::bfs::bfs(
                node,
                |p| full_connections.get(p).unwrap().clone(),
                |p| full_connections.get(p).unwrap().len() < 4,
            )
            .expect("no path from inner node to outer edge of grid")
            .len();
            (node, shortest_path)
        })
        .max_by(|(_, a), (_, b)| a.cmp(b))
        .expect("no paths found")
        .0
        .to_string()
}

fn fully_connected(connections: BTreeMap<u32, HashSet<u32>>) -> BTreeMap<u32, HashSet<u32>> {
    let mut full_connections: BTreeMap<u32, HashSet<u32>> = connections.clone();
    for (k, neighbors) in &connections {
        for neighbor in neighbors {
            full_connections
                .entry(*neighbor)
                .and_modify(|v| {
                    v.insert(*k);
                })
                .or_insert(HashSet::from([*k]));
        }
    }
    full_connections
}

pub fn part2(input: &str) -> String {
    find_coordinate_of_light(input, 2026)
}

fn parse(input: &str) -> BTreeMap<u32, HashSet<u32>> {
    let result: IResult<&str, Vec<(u32, Vec<u32>)>> = separated_list1(
        tag("\n"),
        separated_pair(
            map_res(digit1, str::parse),
            tag("-"),
            separated_list1(tag(","), map_res(digit1, str::parse)),
        ),
    )
    .parse(input);
    let (_, connections) = result.unwrap();
    let connections_map: BTreeMap<u32, HashSet<u32>> = connections
        .into_iter()
        .map(|(k, v)| (k, v.into_iter().collect()))
        .collect();
    connections_map
}

fn find_coordinate_of_light(input: &str, arg: i32) -> String {
    let connections = parse(input.trim());
    let full_connections = fully_connected(connections);

    let known_coordinates = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

    // get the bfs distances from each known point to our unknown point
    let distances = known_coordinates
        .iter()
        .map(|(idx, _)| {
            let distance = pathfinding::directed::bfs::bfs(
                idx,
                |p| full_connections.get(p).unwrap().clone(),
                |p| *p == 2026,
            )
            .unwrap_or_else(|| panic!("no path from {} to 2026", idx))
            .len();
            (idx, distance)
        })
        .collect::<Vec<_>>();

    dbg!(&distances);

    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = r#"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"#;

        let expected = r#"6"#;

        let result = part1(input);
        assert_eq!(result, expected);
    }

    #[test]
    fn test_part2() {
        let input = r#"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"#;

        let expected = r#"12,22"#;

        let result = find_coordinate_of_light(input, 7);
        assert_eq!(result, expected);
    }
}
