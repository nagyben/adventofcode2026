use itertools::Itertools;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{digit1, multispace1, one_of},
    combinator::map_res,
    multi::separated_list0,
};

pub fn part1(input: &str) -> String {
    let instructions = parse(input);

    let permutations: Vec<Vec<&Instruction>> = instructions.iter().combinations(3).collect();

    println!("{}", permutations.len());
    permutations.iter().for_each(|p| dbg(p));

    todo!("Implement part 1");
}

pub fn part2(input: &str) -> String {
    todo!("Implement part 2");
}

fn parse(input: &str) -> Vec<Instruction> {
    let (input, instructions) = separated_list0(multispace1, parse_instruction)
        .parse(input)
        .unwrap();

    instructions
}

fn parse_instruction(input: &str) -> IResult<&str, Instruction> {
    alt((
        parse_append,
        parse_multiply_divide,
        parse_replace,
        parse_octal,
        parse_backspace,
    ))
    .parse(input)
}

fn parse_append(input: &str) -> IResult<&str, Instruction> {
    let (input, _) = tag("[")(input)?;
    let (input, number) = map_res(digit1, str::parse).parse(input)?;
    let (input, _) = tag("]")(input)?;
    Ok((input, Instruction::Append(number)))
}

fn parse_multiply_divide(input: &str) -> IResult<&str, Instruction> {
    let (input, _) = tag("[")(input)?;
    let (input, op) = one_of("*/")(input)?;
    let (input, number) = map_res(digit1, str::parse).parse(input)?;
    let (input, _) = tag("]")(input)?;
    Ok((
        input,
        match op {
            '/' => Instruction::Divide(number),
            '*' => Instruction::Multiply(number),
            _ => unreachable!("invalid key"),
        },
    ))
}

fn parse_replace(input: &str) -> IResult<&str, Instruction> {
    let (input, _) = tag("[")(input)?;
    let (input, from) = map_res(digit1, str::parse).parse(input)?;
    let (input, _) = tag("->")(input)?;
    let (input, to) = map_res(digit1, str::parse).parse(input)?;
    let (input, _) = tag("]")(input)?;
    Ok((input, Instruction::Replace(from, to)))
}

fn parse_octal(input: &str) -> IResult<&str, Instruction> {
    let (input, _) = tag("[")(input)?;
    let (input, _) = tag("oct")(input)?;
    let (input, _) = tag("]")(input)?;
    Ok((input, Instruction::Octal))
}

fn parse_backspace(input: &str) -> IResult<&str, Instruction> {
    let (input, _) = tag("[")(input)?;
    let (input, _) = tag("bksp")(input)?;
    let (input, _) = tag("]")(input)?;
    Ok((input, Instruction::Backspace))
}

fn dbg(instructions: &Vec<&Instruction>) {
    println!(
        "{:?}",
        instructions.iter().map(|i| format!("{:?}", i)).join(",")
    );
}

#[derive(Debug, Eq, PartialEq)]
enum Instruction {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32), // from, to
    Octal,
    Backspace,
}

impl std::fmt::Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[");
        match self {
            Instruction::Append(n) => write!(f, format!("{}", i)),
            Instruction::Multiply(_) => 
            Instruction::Divide(_) => todo!(),
            Instruction::Replace(_, _) => todo!(),
            Instruction::Octal => todo!(),
            Instruction::Backspace => todo!(),
        }
        write!(f, "]")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse() {
        let input = r#"[9] [*9] [/2] [1->9] [oct] [bksp]"#;

        let expected = vec![
            Instruction::Append(9),
            Instruction::Multiply(9),
            Instruction::Divide(2),
            Instruction::Replace(1, 9),
            Instruction::Octal,
            Instruction::Backspace,
        ];

        let actual = parse(input);
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_part1() {
        let input = r#"[9] [*9] [/2] [1->9] [oct] [bksp]"#;

        let expected = r#"4268"#;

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
