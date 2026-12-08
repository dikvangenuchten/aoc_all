use std::{
    collections::HashMap,
    str::{self, FromStr},
};

pub fn solve_day(input_file: &str) -> (String, String) {
    let mut parsed = parse(input_file);
    let a = part_a(&mut parsed);
    let b = part_b(&mut parsed);
    (a, b)
}

#[derive(Debug, PartialEq)]
pub struct PassParameters {
    seed: Vec<char>,
    start: usize,
    length: usize,
    _mem: HashMap<usize, usize>,
    _hit: usize,
    _mis: usize,
}

const fn added_length_after_step(n: usize) -> usize {
    n * (n + 1) / 2
}

fn find_index_binary_search(rel_idx: usize) -> usize {
    let mut l_bound = 0;
    let mut r_bound = usize::MAX.isqrt();
    while l_bound < r_bound {
        let n = (l_bound + r_bound) / 2;
        let l_range = added_length_after_step(n);
        let r_range = added_length_after_step(n + 1);

        if rel_idx < l_range {
            r_bound = n;
        } else if rel_idx >= r_range {
            l_bound = n + 1;
        } else {
            return n + 1;
        }
    }
    panic!("Should not happen");
}

impl PassParameters {
    fn new(seed: &str, start: usize, length: usize) -> Self {
        PassParameters {
            seed: seed.chars().collect(),
            start,
            length,
            _mem: HashMap::new(),
            _hit: 0,
            _mis: 0,
        }
    }

    fn get_character_at(&self, idx: usize) -> char {
        if idx < self.seed.len() {
            self.seed[idx]
        } else {
            let rel_idx = idx - self.seed.len();
            // let remaining = idx - self.seed.len();
            let n = find_index_binary_search(rel_idx);
            // Thus we are in block which starts at init_len + (n * n) / 2)
            let start_block = self.seed.len() + added_length_after_step(n - 1);
            self.get_character_at(start_block + n + n - 2 - idx)
        }
    }

    fn extend_step(&mut self, n: usize) {
        if n == 0 {
            return;
        }
        for i in ((n - 1)..(n + n - 1)).rev() {
            self.seed.push(self.seed[i]);
        }
    }

    fn extend_n_steps(&mut self, n: usize) {
        for i in 1..(n + 1) {
            self.extend_step(i);
        }
    }

    fn seed_str(&self) -> String {
        self.seed.iter().collect()
    }
}
#[derive(Debug, PartialEq)]
pub struct ParseError {}

impl FromStr for PassParameters {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (seed, res) = s.split_once('\n').ok_or(ParseError {})?;
        let (start, length) = res.split_once('\n').ok_or(ParseError {})?;

        if let Some(seed) = seed.strip_prefix("Seed: ")
            && let Ok(start) = start
                .strip_prefix("Password start: ")
                .ok_or(ParseError {})?
                .parse()
            && let Ok(length) = length
                .strip_prefix("Password length: ")
                .ok_or(ParseError {})?
                .parse()
        {
            return Ok(PassParameters::new(seed, start, length));
        }
        Err(ParseError {})
    }
}

pub fn part_a(input: &mut PassParameters) -> String {
    let required_length = input.start + input.length - 1;
    let mut characters = vec![];
    for i in (input.start - 1)..required_length {
        characters.push(input.get_character_at(i));
    }
    characters.iter().collect()
}

pub fn part_b(input: &mut PassParameters) -> String {
    input.start += 100000000000000;
    part_a(input)
}

fn parse(input: &str) -> PassParameters {
    input
        .trim()
        .parse()
        .expect(&format!("Invalid input for day 08: {input}"))
}

#[cfg(test)]
mod tests {
    use std::cmp::Ordering::Equal;

    use super::*;
    use rstest::{fixture, rstest};

    #[fixture]
    fn test_input() -> &'static str {
        return "Seed: abcde\nPassword start: 60\nPassword length: 8";
    }

    #[fixture]
    fn pass_params(test_input: &str) -> PassParameters {
        test_input.parse().expect("Could not parse test_input")
    }

    #[rstest]
    fn test_parse(test_input: &str) {
        let expected = PassParameters::new("abcde", 60, 8);
        assert_eq!(test_input.parse(), Ok(expected))
    }

    #[rstest]
    #[case(1, "abcdea")]
    #[case(2, "abcdecb")]
    #[case(3, "abcdeedc")]
    fn test_extend_step(
        mut pass_params: PassParameters,
        #[case] n: usize,
        #[case] expected_seed: &str,
    ) {
        let expected_seed: Vec<char> = expected_seed.chars().collect();
        pass_params.extend_step(n);
        assert_eq!(pass_params.seed, expected_seed)
    }

    #[rstest]
    #[case(PassParameters::new("01234", 0, 0), 1, '1')]
    #[case(PassParameters::new("01234", 0, 0), 2, '2')]
    #[case(PassParameters::new("01234", 0, 0), 3, '3')]
    #[case(PassParameters::new("01234", 0, 0), 4, '4')]
    #[case(PassParameters::new("01234", 0, 0), 5, '0')]
    #[case(PassParameters::new("01234", 0, 0), 6, '2')]
    #[case(PassParameters::new("01234", 0, 0), 7, '1')]
    #[case(PassParameters::new("01234", 0, 0), 8, '4')]
    #[case(PassParameters::new("01234", 0, 0), 9, '3')]
    #[case(PassParameters::new("01234", 0, 0), 10, '2')]
    fn test_get_character_at(
        #[case] mut pass_params: PassParameters,
        #[case] n: usize,
        #[case] expected: char,
    ) {
        assert_eq!(pass_params.get_character_at(n), expected)
    }

    #[rstest]
    #[case(PassParameters::new("01234", 0, 0), 1, "012340")]
    #[case(PassParameters::new("01234", 0, 0), 2, "01234021")]
    #[case(PassParameters::new("01234", 0, 0), 3, "01234021432")]
    fn test_extend_n_steps(
        #[case] mut pass_params: PassParameters,
        #[case] n: usize,
        #[case] expected_seed: &str,
    ) {
        let expected_seed: Vec<char> = expected_seed.chars().collect();
        let init_len = pass_params.seed.len();
        pass_params.extend_n_steps(n);
        for (i, c) in pass_params.seed.iter().enumerate() {
            let _index = i as i32 - init_len as i32;
        }
        assert_eq!(pass_params.seed, expected_seed);
    }

    #[rstest]
    fn test_part_a(test_input: &str) {
        let mut parsed = parse(&test_input);
        assert_eq!(part_a(&mut parsed), "dceacbed");
    }

    #[rstest]
    fn test_part_b(test_input: &str) {
        let mut parsed = parse(test_input);
        assert_eq!(part_b(&mut parsed), "edebcaac");
    }

    fn find_index_block(rel_idx: usize) -> usize {
        let mut n = 1;
        while added_length_after_step(n) <= rel_idx {
            n += 1;
        }
        n
    }

    #[rstest]
    #[case(1)]
    #[case(10)]
    #[case(100)]
    #[case(1000)]
    #[case(1_000_000_000)]
    #[case(100_000_000_000_000)]
    fn test_binary_search_against_ref(#[case] idx: usize) {
        let expected = find_index_block(idx);
        let actual = find_index_binary_search(idx);
        assert_eq!(actual, expected);
    }
}
