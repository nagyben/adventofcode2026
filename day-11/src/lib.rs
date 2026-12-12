use pest::{
    Parser,
    iterators::{Pair, Pairs},
};
use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "grammar.pest"]
pub struct LogisticsParser;

#[derive(Debug)]
struct Statement {
    op: Operation,
    conditional: Option<Condition>,
}

#[derive(Debug)]
enum Operation {
    Add(i64),      // acc = acc + num, num can be negative
    Subtract(i64), // acc = num - acc
}

#[derive(Debug)]
enum Condition {
    Gt(i64), // if acc > num
    Lt(i64), // if acc < num
}

pub fn part1(input: &str) -> String {
    let program = parse(input);
    run(program, 2026).to_string()
}

fn run(program: Vec<Statement>, init: i64) -> i64 {
    let mut register = init;
    for s in program {
        match s.conditional {
            Some(Condition::Gt(num)) if register <= num => continue,
            Some(Condition::Lt(num)) if register >= num => continue,
            _ => (),
        }
        match s.op {
            Operation::Add(num) => register += num,
            Operation::Subtract(num) => register = num - register,
        }
    }
    register
}

fn parse(input: &str) -> Vec<Statement> {
    LogisticsParser::parse(Rule::program, input)
        .expect("unsuccessful parse")
        .next()
        .unwrap()
        .into_inner()
        .filter(|pair| pair.as_rule() == Rule::statement)
        .map(|pair| parse_statement(pair.into_inner()))
        .collect::<Vec<_>>()
}

fn parse_statement(mut pairs: Pairs<Rule>) -> Statement {
    Statement {
        op: parse_operation(pairs.next().unwrap()),
        conditional: pairs.next().map(|pair| parse_condition(pair)),
    }
}

fn parse_condition(pair: Pair<Rule>) -> Condition {
    let mut children = pair.into_inner();
    let rule = children.next().unwrap().as_rule();
    let num = children.next().unwrap().as_str().parse::<i64>().unwrap();
    match rule {
        Rule::gt => Condition::Gt(num),
        Rule::lt => Condition::Lt(num),
        _ => unreachable!(),
    }
}

fn parse_operation(pair: Pair<Rule>) -> Operation {
    let rule = pair.as_rule();
    let num = pair.into_inner().as_str().parse::<i64>().unwrap();
    match rule {
        Rule::add => Operation::Add(num),
        Rule::subtract => Operation::Subtract(num),
        _ => unreachable!(),
    }
}

pub fn part2(input: &str) -> String {
    todo!("Implement part 2");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = r#"acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359"#;

        let expected = r#"3545"#;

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
