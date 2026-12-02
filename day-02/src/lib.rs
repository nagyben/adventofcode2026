use std::collections::HashMap;

use itertools::Itertools;

pub fn part1(input: &str) -> String {
    let pattern: Vec<char> = "roygbv".chars().collect();

    let mut steps: usize = 0;
    let mut i: usize = 0;
    for c in input.trim().chars() {
        if c == pattern[i] {
            steps += 1;
            wrapping_increment(&mut i, pattern.len() - 1);
        }
        while c != pattern[i] {
            steps += 1;
            wrapping_increment(&mut i, pattern.len() - 1);
        }
    }
    steps.to_string()
}

fn wrapping_increment(i: &mut usize, max: usize) {
    *i += 1;
    if *i > max {
        *i = 0;
    }
}

pub fn part2(input: &str) -> String {
    let order = HashMap::from([('r', 0), ('v', 1), ('b', 2), ('g', 3), ('y', 4), ('o', 5)]);
    let modified_input = input
        .trim()
        .chars()
        .sorted_by(|a, b| order.get(a).unwrap().cmp(order.get(b).unwrap()))
        .collect::<String>();
    part1(&modified_input)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[rstest]
    #[case("roygbv", "11")]
    #[case("vbgyor", "30")]
    #[case("vvvvvv", "35")]
    fn test_part1(#[case] input: &str, #[case] expected: String) {
        let result = part1(input);
        assert_eq!(result, expected);
    }

    #[rstest]
    #[case("vrvbvg", "33")]
    #[case("groovyyoyo", "55")]
    #[case("roygbvroygbvroygbv", "103")]
    fn test_part2(#[case] input: &str, #[case] expected: String) {
        let result = part2(input);
        assert_eq!(result, expected);
    }
}
