use nom::{
    IResult, Parser,
    bytes::complete::tag,
    character::complete::{alpha1, digit1},
    combinator::map_res,
    sequence::preceded,
};

pub fn part1(input: &str) -> String {
    let (_, (seed, start, length)) = parse(input.trim()).unwrap();
    let mut extended_seed = seed.to_string();
    let min_length = start + length;
    let mut i = 0;
    while extended_seed.len() < min_length as usize {
        let to_append = extended_seed[i..=2 * i].chars().rev().collect::<String>();
        extended_seed.push_str(&to_append);
        i += 1;
    }
    extended_seed[(start - 1) as usize..(start + length - 1) as usize].to_string()
}

pub fn part2(input: &str) -> String {
    todo!("Implement part 2");
}

fn parse(input: &str) -> IResult<&str, (&str, u32, u32)> {
    let (input, seed) = preceded(tag("Seed: "), alpha1).parse(input)?;
    let (input, start) = preceded(tag("Password start: "), map_res(digit1, str::parse::<u32>))
        .parse(input.trim())?;
    let (input, length) = preceded(tag("Password length: "), map_res(digit1, str::parse::<u32>))
        .parse(input.trim())?;
    Ok((input, (seed, start, length)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = r#"Seed: abcde
Password start: 60
Password length: 8
"#;

        let expected = r#"dceacbed"#;

        let result = part1(input);
        assert_eq!(result, expected);
    }

    #[test]
    fn test_part2() {
        let input = r#"Seed: abcde
Password start: 60
Password length: 8
"#;

        let expected = r#"edebcaac"#;

        let result = part2(input);
        assert_eq!(result, expected);
    }
}
