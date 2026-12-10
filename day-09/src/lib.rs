use std::collections::HashMap;

pub fn part1(input: &str) -> String {
    let board: Board = input
        .trim()
        .split("\n")
        .map(|row| row.trim().chars().collect())
        .collect();
    dbg_board(&board);
    let fixed_board = fix_board(&board);
    println!("======================");
    dbg_board(&fixed_board);
    cost(&fixed_board).to_string()
}

pub fn part2(input: &str) -> String {
    todo!("Implement part 2");
}

type Board = Vec<Vec<char>>;

fn fix_board(board: &Board) -> Board {
    let mut new_board: Board = init_new_board(board);
    let mut watermark = (0, 0);
    let mut cur_pointer = (0, 0);

    while cur_pointer != (board.len(), board.len()) {
        let (x, y) = cur_pointer;
        if x >= board.len() || y >= board.len() {
            break;
        }

        if new_board[y][x] == '.' {
            if let Some(trace) = infer_trace_at_position(&new_board, cur_pointer) {
                new_board[y][x] = trace;
                cur_pointer = watermark;
            } else {
                if x + 1 > board.len() - 1 {
                    cur_pointer = (0, y + 1);
                } else {
                    cur_pointer = (x + 1, y);
                }
            }
        } else {
            if x >= board.len() - 1 {
                cur_pointer = (0, y + 1);
            } else {
                cur_pointer = (x + 1, y);
            }
        }
    }
    new_board
}

fn init_new_board(board: &Board) -> Board {
    // clone the existing board and prefill the corners
    let mut new_board = board.clone();
    let max_x = board[0].len() - 1;
    let max_y = board.len() - 1;
    new_board[0][0] = 'F'; // top left
    new_board[0][max_x] = '7'; // top right
    new_board[max_y][0] = 'L'; // bottom left
    new_board[max_y][max_x] = 'J'; // bottom right
    new_board
}

fn cost(board: &Board) -> usize {
    let trace_cost = HashMap::from([('|', 2), ('-', 3), ('F', 5), ('7', 7), ('L', 11), ('J', 13)]);
    board
        .iter()
        .enumerate()
        .map(|(y, row)| {
            row.iter().enumerate().fold(0, |acc, (x, v)| {
                let position_factor = 1 + y + 1000 * x;
                if ['.', '#'].contains(v) {
                    acc
                } else {
                    acc + trace_cost.get(v).unwrap() * position_factor
                }
            })
        })
        .sum()
}

#[derive(PartialEq, Clone, Copy)]
enum Connection {
    Require,
    Prevent,
    Maybe,
}

impl Connection {
    pub fn required(&self) -> bool {
        *self == Connection::Require
    }

    pub fn maybe(&self) -> bool {
        *self == Connection::Maybe
    }
    pub fn prevented(&self) -> bool {
        *self == Connection::Prevent
    }

    pub fn required_or_maybe(&self) -> bool {
        *self == Connection::Require || *self == Connection::Maybe
    }
}

fn infer_trace_at_position(board: &Board, pos: (usize, usize)) -> Option<char> {
    // check each neighbor in each direction and determine whether it is constrained connection is possible
    // bounds check first: if we are at the edge of the board, we can't make a connection in that direction
    let up = connects(board, pos, (0, -1), vec!['|', 'F', '7']);
    let down = connects(board, pos, (0, 1), vec!['|', 'L', 'J']);
    let left = connects(board, pos, (-1, 0), vec!['-', 'L', 'F']);
    let right = connects(board, pos, (1, 0), vec!['-', 'J', '7']);

    let num_required_connections = [left, right, up, down]
        .iter()
        .filter(|v| v.required())
        .count();
    let num_maybe_connections = [left, right, up, down].iter().filter(|v| v.maybe()).count();
    let num_prevent_connections = [left, right, up, down]
        .iter()
        .filter(|v| v.prevented())
        .count();

    if num_required_connections == 2 {
        if up.required() && down.required() {
            return Some('|');
        }
        if up.required() && right.required() {
            return Some('L');
        }
        if up.required() && left.required() {
            return Some('J');
        }
        if left.required() && right.required() {
            return Some('-');
        }
        if left.required() && down.required() {
            return Some('7');
        }
        if right.required() && down.required() {
            return Some('F');
        }

        unreachable!("2 cardinal directions must match")
    } else if num_required_connections == 1 && num_maybe_connections == 1 {
        if up.required_or_maybe() && down.required_or_maybe() {
            return Some('|');
        }
        if up.required_or_maybe() && right.required_or_maybe() {
            return Some('L');
        }
        if up.required_or_maybe() && left.required_or_maybe() {
            return Some('J');
        }
        if left.required_or_maybe() && right.required_or_maybe() {
            return Some('-');
        }
        if left.required_or_maybe() && down.required_or_maybe() {
            return Some('7');
        }
        if right.required_or_maybe() && down.required_or_maybe() {
            return Some('F');
        }
        unreachable!("2 cardinal directions must match")
    } else if num_prevent_connections == 2 {
        if up.prevented() && down.prevented() {
            return Some('-');
        }
        if up.prevented() && left.prevented() {
            return Some('F');
        }
        if up.prevented() && right.prevented() {
            return Some('7');
        }
        if left.prevented() && down.prevented() {
            return Some('L');
        }
        if left.prevented() && right.prevented() {
            return Some('|');
        }
        if right.prevented() && down.prevented() {
            return Some('J');
        }
        unreachable!("2 cardinal directions must match")
    } else {
        // we don't have enough information to know what trace is missing
        None
    }
}

fn connects(
    board: &Board,
    (x, y): (usize, usize),
    (dx, dy): (i32, i32),
    matches: Vec<char>,
) -> Connection {
    let (x, y) = (x as i32 + dx, y as i32 + dy);
    if y < 0 || x < 0 || y >= board.len() as i32 || x >= board.len() as i32 {
        Connection::Prevent
    } else {
        let v = board[y as usize][x as usize];
        if v == '.' {
            Connection::Maybe
        } else if matches.contains(&v) {
            Connection::Require
        } else {
            Connection::Prevent
        }
    }
}

fn dbg_board(board: &Board) {
    board
        .iter()
        .for_each(|row| println!("{}", row.iter().collect::<String>()))
}

#[cfg(test)]
mod tests {
    use super::*;

    use rstest::*;

    #[rstest]
    #[case(
        r#"...#..
......
F...F.
L..7..
......
...#.."#,
        290521
    )]
    #[case(
        r#"
     F-7
     |#|
     L-J
     "#,
        50104
    )]
    #[case(
        r#"..........
     .|.F..|...
     ..|....-..
     ...L.F-..J
     L...#...-.
     .....-...|
     ..7#L..|..
     |.........
     ..||..-.-.
     .........."#,
        1853455
    )]
    fn test_part1(#[case] input: &str, #[case] expected: u32) {
        let actual = part1(input);
        assert_eq!(actual, expected.to_string());
    }

    #[test]
    fn test_part2() {
        let input = r#""#;

        let expected = r#""#;

        let result = part2(input);
        assert_eq!(result, expected);
    }
}
