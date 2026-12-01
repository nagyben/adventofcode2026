use std::collections::BTreeMap;

pub fn part1(input: &str) -> String {
    let mut counts = sort_ids_ascending(input);
    counts.reverse();

    format!("{}", counts[0].0 * counts[1].0 * counts[2].0)
}

pub fn part2(input: &str) -> String {
    let mut counts = sort_ids_ascending(input);

    format!("{}", counts[0].0 * counts[1].0 * counts[2].0)
}

fn sort_ids_ascending(input: &str) -> Vec<(usize, usize)> {
    let ids: Vec<&str> = input.split("\n").collect();
    let mut counts_map: BTreeMap<usize, usize> = BTreeMap::new();
    for id in ids {
        if id.is_empty() {
            continue;
        }
        let id_parsed = id.parse::<usize>().unwrap();
        counts_map
            .entry(id_parsed)
            .and_modify(|i| *i += 1)
            .or_insert(1);
    }

    let mut counts: Vec<(usize, usize)> = counts_map.into_iter().collect();

    counts.sort_by_key(|(_, a)| *a);
    counts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"#;

        let expected = r#"186276"#;

        let result = part1(input);
        assert_eq!(result, expected);
    }

    #[test]
    fn test_part2() {
        let input = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"#;

        let expected = r#"193050"#;

        let result = part2(input);
        assert_eq!(result, expected);
    }
}
