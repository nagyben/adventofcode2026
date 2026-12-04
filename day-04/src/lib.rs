use itertools::Itertools;

pub fn part1(input: &str) -> String {
    let total_instructions = input
        .trim()
        .split("\n")
        .fold(0, |acc, barcode| acc + min_instructions(barcode));
    total_instructions.to_string()
}

fn min_instructions(input: &str) -> usize {
    // start with instructions of length = 1 and work our way up
    // the max it can ever be is the length of the input, so that's our upper bound
    'outer: for n_instructions in 0..input.len() {
        for i in 0..=n_instructions {
            // collect every nth character into a list, starting from the ith character
            let every_nth_chars: Vec<char> = (i..input.len())
                .step_by(n_instructions + 1)
                .map(|i| input.chars().nth(i).unwrap())
                .collect();

            // every nth character must either be the same or a '?'
            if !every_nth_chars.iter().filter(|c| **c != '?').all_equal() {
                // if not, then we have the wrong number of instructions
                continue 'outer;
            }
        }
        // if we reach here then we've found a solution
        return n_instructions + 1;
    }
    unreachable!("impossible outcome")
}

pub fn part2(input: &str) -> String {
    // this takes like a minute to run lol
    // but it does eventually give the right answer
    let unified_barcode = input.trim().split("\n").join("");
    let total_instructions = min_instructions(&unified_barcode);
    total_instructions.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[rstest]
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??", 4)]
    #[case("??b?????", 1)]
    #[case("???", 1)]
    fn test_min_instructions(#[case] input: &str, #[case] expected: usize) {
        let actual = min_instructions(input);
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_part1() {
        let input = r#"
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
"#;

        let expected = r#"16"#;

        let result = part1(input);
        assert_eq!(result, expected);
    }

    #[test]
    fn test_part2() {
        let input = r#"rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"#;

        let expected = r#"16"#;

        let result = part2(input);
        assert_eq!(result, expected);
    }
}
