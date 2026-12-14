use itertools::{Itertools, iproduct};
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

    // all 3-button permutations
    let mut permutations: Vec<Vec<_>> = iproduct!(
        instructions.iter(),
        instructions.iter(),
        instructions.iter()
    )
    .map(|v| vec![v.0, v.1, v.2])
    .collect();

    // all 2-button permutations
    permutations
        .extend(iproduct!(instructions.iter(), instructions.iter()).map(|v| vec![v.0, v.1]));

    // all 1-button permutations
    permutations.extend(instructions.iter().map(|v| vec![v]));

    permutations
        .iter()
        .map(|program| run(program))
        .unique()
        .sum::<u32>()
        .to_string()
}

pub fn part2(input: &str) -> String {
    let buttons = parse(input);
    let paths = pathfinding::directed::bfs::bfs_reach(0, |register| {
        buttons
            .iter()
            .map(move |i| i.execute(*register))
            .filter(|register| *register < 10_000)
            .collect::<Vec<_>>()
    })
    .collect::<Vec<_>>();
    paths.iter().unique().sum::<u32>().to_string()
}

fn run(program: &Vec<&Instruction>) -> u32 {
    let mut register = 0;
    for instruction in program {
        register = instruction.execute(register);
    }
    register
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

#[derive(Eq, PartialEq, Clone, Copy)]
enum Instruction {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32), // from, to
    Octal,
    Backspace,
}

impl Instruction {
    pub fn execute(&self, register: u32) -> u32 {
        match self {
            Instruction::Append(n) => format!("{}{}", register, n).parse::<u32>().unwrap(),
            Instruction::Multiply(n) => register * n,
            Instruction::Divide(n) => register / n,
            Instruction::Replace(a, b) => register
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse::<u32>()
                .unwrap_or(0),
            Instruction::Octal => format!("{:o}", register).parse::<u32>().unwrap(),
            Instruction::Backspace => {
                let mut tmp = register.to_string();
                tmp.pop();
                tmp.parse::<u32>().unwrap_or(0)
            }
        }
    }
}

impl std::fmt::Debug for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[")?;
        match self {
            Instruction::Append(n) => write!(f, "{}", n)?,
            Instruction::Multiply(n) => write!(f, "*{}", n)?,
            Instruction::Divide(n) => write!(f, "/{}", n)?,
            Instruction::Replace(a, b) => write!(f, "{}->{}", a, b)?,
            Instruction::Octal => write!(f, "oct")?,
            Instruction::Backspace => write!(f, "bksp")?,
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
        let input = r#"[9] [*9] [/2] [1->9] [oct] [bksp]"#;

        let expected = r#"35332647"#;

        let result = part2(input);
        assert_eq!(result, expected);
    }
}
