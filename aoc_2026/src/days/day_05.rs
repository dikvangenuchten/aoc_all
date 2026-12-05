use std::{collections::HashSet, str::FromStr};

pub fn solve_day(input_file: &str) -> (u32, u32) {
    let parsed = parse(input_file);
    let a = part_a(&parsed);
    let b = part_b(&parsed);
    (a, b)
}

struct State {
    number: u32,
}

impl State {
    fn new(n: u32) -> State {
        State { number: n }
    }

    fn do_instructions(mut self, insts: &[&Instructions]) -> Self {
        for inst in insts {
            self = self.do_instruction(inst);
        }
        self
    }

    fn do_instruction(self, inst: &Instructions) -> Self {
        let number = inst.execute(self.number);
        State { number }
    }
}

fn to_oct(x: u32) -> u32 {
    let mut oct = vec![];
    let mut rem = x;
    for i in (0..10).rev() {
        let rhs = 8_u32.pow(i);
        let x = rem / rhs;
        oct.push(x);
        rem = rem.rem_euclid(rhs);
        assert!(x <= 8);
    }
    oct.iter().fold(0, |c, x| c * 10 + x)
}

#[derive(Debug, PartialEq)]
enum Instructions {
    Append(u32),
    Mul(u32),
    Div(u32),
    Replace(u32, u32),
    Oct(),
    Bksp(),
}

#[derive(Debug, Clone, Copy, Hash, PartialEq)]
struct InvalidInstruction;

impl FromStr for Instructions {
    type Err = InvalidInstruction;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let chars: Vec<char> = s.chars().collect();
        if chars.len() == 3 {
            return Ok(Instructions::Append((chars[1] as u32) - 48));
        }
        return match chars[1] {
            '*' => Ok(Instructions::Mul((chars[2] as u32) - 48)),
            '/' => Ok(Instructions::Div((chars[2] as u32) - 48)),
            'o' => Ok(Instructions::Oct()),
            'b' => Ok(Instructions::Bksp()),
            a if a.is_digit(10) => Ok(Instructions::Replace(
                chars[1] as u32 - 48,
                chars[4] as u32 - 48,
            )),
            _ => Err(InvalidInstruction),
        };
    }
}

impl Instructions {
    fn execute(&self, x: u32) -> u32 {
        let new_x = match self {
            Instructions::Append(a) => x * 10 + a,
            Instructions::Mul(a) => x * a,
            Instructions::Div(a) => x / a,
            Instructions::Replace(a, b) => x
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Instructions::Oct() => to_oct(x),
            Instructions::Bksp() => x / 10,
        };
        if new_x > 9999 {
            return x;
        }
        new_x
    }
}

fn part_a(input: &[Instructions]) -> u32 {
    let mut numbers = HashSet::with_capacity(128);
    for i_a in input {
        numbers.insert(State::new(0).do_instruction(i_a).number);
        for i_b in input {
            numbers.insert(State::new(0).do_instructions(&[i_a, i_b]).number);
            for i_c in input {
                numbers.insert(State::new(0).do_instructions(&[i_a, i_b, i_c]).number);
            }
        }
    }
    numbers.drain().sum()
}

fn part_b(input: &[Instructions]) -> u32 {
    let mut known_states = HashSet::new();
    let mut todo = Vec::new();
    todo.push(0_u32);

    while let Some(state) = todo.pop() {
        for inst in input {
            let new_state = inst.execute(state);
            if known_states.insert(new_state) {
                todo.push(new_state);
            }
        }
    }
    known_states.drain().sum()
}

fn parse(input: &str) -> Vec<Instructions> {
    input
        .trim()
        .split(" ")
        .map(|s| Instructions::from_str(s))
        .collect::<Result<Vec<_>, _>>()
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::days::read_test_day_input;
    use rstest::rstest;

    #[rstest]
    #[case("[*1]", Instructions::Mul(1))]
    #[case("[*9]", Instructions::Mul(9))]
    #[case("[/2]", Instructions::Div(2))]
    #[case("[/9]", Instructions::Div(9))]
    #[case("[oct]", Instructions::Oct())]
    #[case("[bksp]", Instructions::Bksp())]
    #[case("[3]", Instructions::Append(3))]
    #[case("[4->5]", Instructions::Replace(4, 5))]
    fn test_parse_inst(#[case] input: &str, #[case] inst: Instructions) {
        assert_eq!(input.parse::<Instructions>(), Ok(inst))
    }

    #[rstest]
    #[case("[/2] [*8] [3] [oct] [1->9] [4] [bksp] [0->9] [*6]", vec![
        Instructions::Div(2),
        Instructions::Mul(8),
        Instructions::Append(3),
        Instructions::Oct(),
        Instructions::Replace(1,9),
        Instructions::Append(4),
        Instructions::Bksp(),
        Instructions::Replace(0,9),
        Instructions::Mul(6),
    ])]
    fn test_parse(#[case] input: &str, #[case] expected: Vec<Instructions>) {
        assert_eq!(parse(input), expected)
    }

    #[rstest]
    #[case(11, Instructions::Bksp(), 1)]
    #[case(123, Instructions::Oct(), 173)]
    #[case(125, Instructions::Oct(), 175)]
    #[case(900, Instructions::Oct(), 1604)]
    fn test_instruction(#[case] n: u32, #[case] inst: Instructions, #[case] expected: u32) {
        assert_eq!(inst.execute(n), expected)
    }

    #[rstest]
    fn test_part_a() {
        let input_file = read_test_day_input("05");
        let parsed = parse(&input_file);
        assert_eq!(part_a(&parsed), 4268);
    }

    #[rstest]
    fn test_part_b() {
        let input_file = read_test_day_input("05");
        let parsed = parse(&input_file);
        assert_eq!(part_b(&parsed), 35332647);
    }
}
