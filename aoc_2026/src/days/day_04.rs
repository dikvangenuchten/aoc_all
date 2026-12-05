use std::{collections::HashSet, str::FromStr};

pub fn solve_day(input_file: &str) -> (u32, u32) {
    let parsed = parse(input_file);
    let a = part_a(parsed);
    let b = part_b(parsed);
    (a, b)
}

struct Barcode {
    code: Vec<char>,
}

impl Barcode {
    fn unique_colors(&self) -> HashSet<char> {
        self.code
            .iter()
            .cloned()
            .filter(|c| c != &'?')
            .collect::<HashSet<char>>()
    }

    fn scan(&self, instruction: &[char]) -> bool {
        let instruction_len = instruction.len();
        if instruction_len == 0 {
            return false;
        }
        for (i, c) in self.code.iter().enumerate() {
            if c != &instruction[i % instruction_len] && c != &'?' {
                return false;
            }
        }
        true
    }
}

impl FromStr for Barcode {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Barcode {
            code: s.chars().collect(),
        })
    }
}

pub fn part_a(input: &str) -> u32 {
    input
        .lines()
        .map(|line| line.parse::<Barcode>().unwrap())
        .map(|b| smart_solve(&b))
        .sum()
}

fn smart_solve(barcode: &Barcode) -> u32 {
    for cost in 1..barcode.code.len() {
        if dynamic_fill(barcode, cost) {
            return cost as u32;
        }
    }
    barcode.code.len() as u32
}

fn dynamic_fill(barcode: &Barcode, cost: usize) -> bool {
    let mut instruction = vec!['*'; cost];
    for (i, c) in barcode.code.iter().enumerate() {
        if *c == '?' || *c == instruction[i % cost] {
            continue;
        } else if instruction[i % cost] == '*' {
            instruction[i % cost] = *c;
        } else {
            return false;
        }
    }
    true
}

#[allow(dead_code)]
fn brute_force(barcode: Barcode) -> u32 {
    let colors = barcode.unique_colors().drain().collect::<Vec<char>>();
    if colors.is_empty() {
        return 1;
    }
    for i in 1..barcode.code.len() {
        let instruction = &mut Vec::with_capacity(i);
        if let Some(instruction) = id_search_recursive(&barcode, instruction, &colors, i) {
            return instruction.len() as u32;
        }
    }
    barcode.code.len() as u32
}

#[allow(dead_code)]
fn id_search_recursive(
    barcode: &Barcode,
    instruction: &mut Vec<char>,
    colors: &[char],
    max_len: usize,
) -> Option<Vec<char>> {
    if barcode.scan(instruction) {
        return Some(instruction.to_vec());
    }
    if instruction.len() >= max_len {
        return None;
    }
    for &color in colors {
        instruction.push(color);
        if let Some(result) = id_search_recursive(barcode, instruction, colors, max_len) {
            return Some(result);
        }
        instruction.pop();
    }
    None
}

pub fn part_b(input: &str) -> u32 {
    let barcode = input.replace("\n", "").parse::<Barcode>().unwrap();
    smart_solve(&barcode)
}

fn parse(input: &str) -> &str {
    input
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::days::read_test_day_input;
    use rstest::rstest;

    #[rstest]
    #[case("rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???")]
    fn test_part_a(#[case] input: &str) {
        let parsed = parse(&input);
        assert_eq!(part_a(parsed), 16);
    }

    #[rstest]
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??", 4)]
    #[case("??b?????", 1)]
    #[case("???", 1)]
    // #[case(
    // "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r",
    // 16
    // )]
    fn test_solve_barcode(#[case] barcode: Barcode, #[case] expected_cost: u32) {
        assert_eq!(brute_force(barcode), expected_cost);
    }

    #[rstest]
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??", 4)]
    #[case("??b?????", 1)]
    #[case("???", 1)]
    #[case(
        "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r",
        16
    )]
    fn test_solve_smart(#[case] barcode: Barcode, #[case] expected_cost: u32) {
        assert_eq!(smart_solve(&barcode), expected_cost);
    }

    #[rstest]
    #[case("rgbrgbrgbr", "rgb", true)]
    #[case("rgbrgbrgbr", "rg", false)]
    fn test_scan(#[case] barcode: Barcode, #[case] instruction: &str, #[case] expected: bool) {
        assert_eq!(
            barcode.scan(&instruction.chars().collect::<Vec<char>>()),
            expected
        );
    }

    #[rstest]
    #[case(
        "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r"
    )]
    fn test_part_b(#[case] input: &str) {
        let parsed = parse(&input);
        assert_eq!(part_b(parsed), 16);
    }
}
