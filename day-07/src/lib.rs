use std::collections::HashMap;

use nom::{
    IResult, Parser,
    branch::alt,
    bytes::tag,
    character::complete::{alpha1, digit1, newline},
    combinator::map_res,
    multi::separated_list1,
    sequence::{preceded, separated_pair},
};

pub fn part1(input: &str) -> String {
    let map = parse(input.trim());
    let coords = map.get("SHOVEL").unwrap().evaluate(&map);
    format!("{},{}", coords.0, coords.1)
}

pub fn part2(input: &str) -> String {
    let map = parse(input.trim());
    let coords = map.get("X").unwrap().evaluate(&map);
    format!("{},{}", coords.0, coords.1)
}

fn parse(input: &str) -> HashMap<&str, Location<'_>> {
    let (_, r) = separated_list1(newline, parse_location)
        .parse(input)
        .unwrap();

    r.into_iter().collect()
}

fn parse_location(input: &str) -> IResult<&str, (&str, Location<'_>)> {
    let (input, name) = alpha1.parse(input)?;
    let (input, location) = alt((parse_absolute, parse_relative, parse_between)).parse(input)?;
    Ok((input, (name, location)))
}

fn parse_absolute(input: &str) -> IResult<&str, Location<'_>> {
    let (input, _) = tag(" is at ").parse(input)?;
    let (input, (x, y)) = separated_pair(
        map_res(digit1, str::parse::<i32>),
        tag(","),
        map_res(digit1, str::parse::<i32>),
    )
    .parse(input)?;
    Ok((input, Location::Absolute(x, y)))
}

fn parse_relative(input: &str) -> IResult<&str, Location<'_>> {
    let (input, _) = tag(" is ").parse(input)?;
    let (input, (x, y)) = parse_xy.parse(input)?;
    let (input, _) = tag(" from ").parse(input)?;
    let (input, from) = alpha1(input)?;
    Ok((input, Location::Relative(x, y, from)))
}

fn parse_between(input: &str) -> IResult<&str, Location<'_>> {
    let (input, _) = tag(" is between ").parse(input)?;
    let (input, a) = alpha1(input)?;
    let (input, _) = tag(" and ").parse(input)?;
    let (input, b) = alpha1(input)?;
    Ok((input, Location::Between(a, b)))
}

fn parse_xy(input: &str) -> IResult<&str, (i32, i32)> {
    separated_pair(
        alt((parse_positive_i32, parse_negative_i32)),
        tag(","),
        alt((parse_positive_i32, parse_negative_i32)),
    )
    .parse(input)
}

fn parse_positive_i32(input: &str) -> IResult<&str, i32> {
    preceded(tag("+"), map_res(digit1, str::parse::<i32>)).parse(input)
}

fn parse_negative_i32(input: &str) -> IResult<&str, i32> {
    let (input, num) = preceded(tag("-"), map_res(digit1, str::parse::<i32>)).parse(input)?;
    Ok((input, -num))
}

#[derive(Debug, Clone, Copy)]
enum Location<'a> {
    Absolute(i32, i32),
    Relative(i32, i32, &'a str),
    Between(&'a str, &'a str),
}

impl Location<'_> {
    pub fn evaluate(&self, map: &HashMap<&str, Location<'_>>) -> (i32, i32) {
        match self {
            Location::Absolute(x, y) => (*x, *y),
            Location::Relative(x, y, name) => {
                let location = *map
                    .get(name)
                    .unwrap_or_else(|| panic!("{} not in map", name));
                let (xl, yl) = location.evaluate(map);
                (xl + x, yl + y)
            }
            Location::Between(a, b) => {
                let loc_a = *map.get(a).unwrap_or_else(|| panic!("{} not in map", a));
                let loc_b = *map.get(b).unwrap_or_else(|| panic!("{} not in map", b));
                let (xa, ya) = loc_a.evaluate(map);
                let (xb, yb) = loc_b.evaluate(map);
                ((xa + xb) / 2, (ya + yb) / 2)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    static INPUT: &str = r#"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"#;

    #[test]
    fn test_part1() {
        let input = r#"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"#;

        let expected = r#"10185,13797"#;

        let result = part1(input);
        assert_eq!(result, expected);
    }

    #[rstest]
    #[case::a("A", (10606,13707))]
    #[case::b("B", (10623,13546))]
    #[case::c("C", (10410,13777))]
    #[case::d("D", (10501,13717))]
    #[case::e("E", (10379,13888))]
    #[case::f("F", (9960,13817))]
    #[case::shovel("SHOVEL", (10185,13797))]
    fn test_evaluate(#[case] name: &str, #[case] expected: (i32, i32)) {
        let map = parse(INPUT);
        let location = map.get(name).unwrap();
        let actual = location.evaluate(&map);
        assert_eq!(expected, actual);
    }
}
