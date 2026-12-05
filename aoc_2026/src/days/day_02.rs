use std::collections::HashMap;

pub fn solve_day(input_file: &str) -> (u32, u32) {
    let parsed = parse(input_file);
    let a = part_a(parsed);
    let b = part_b(parsed);
    (a, b)
}

fn get_index(c: char) -> u32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        unkown => panic!("Unknown waypoint: {unkown:?}"),
    }
}

fn distance(cur_idx: u32, next_idx: u32) -> u32 {
    if next_idx < cur_idx {
        6 - (cur_idx - next_idx)
    } else if next_idx == cur_idx {
        6
    } else {
        next_idx - cur_idx
    }
}

pub fn part_a(input: &str) -> u32 {
    let mut pos = 0;
    let mut cur_idx = 0;
    for waypoint in input.chars() {
        let index = get_index(waypoint);
        pos += distance(cur_idx, index);
        cur_idx = index;
    }
    pos
}

pub fn part_b(input: &str) -> u32 {
    // Reorder the input such that we get the furthest route
    // E.g. input "rybryb" would be reordered to "rrbbyy"
    let mut counts = input.chars().fold(
        HashMap::<char, u32>::with_capacity(6),
        |mut h: HashMap<char, u32>, n: char| {
            *h.entry(n.to_owned()).or_default() += 1;
            h
        },
    );
    let mut pos = 0;
    let mut cur = 'r';
    for c in ['r', 'v', 'b', 'g', 'y', 'o'] {
        if let Some(count) = counts.remove(&c) {
            pos += 6 * count;
            if cur != c {
                pos += distance(get_index(cur), get_index(c));
                pos -= 6
            }
            cur = c;
        }
    }
    pos
}

fn parse(input: &str) -> &str {
    input.trim()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::days::read_test_day_input;
    use rstest::rstest;

    #[rstest]
    fn test_part_a() {
        let input_file = read_test_day_input("02");
        let parsed = parse(&input_file);
        assert_eq!(part_a(parsed), 11);
    }

    #[rstest]
    #[case("roygbv", 11)]
    #[case("obbvb", 16)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn test_part_a_multi(#[case] input: &str, #[case] expected: u32) {
        assert_eq!(part_a(input), expected);
    }

    #[rstest]
    #[case("vrvbvg", 33)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    fn test_part_b_multi(#[case] input: &str, #[case] expected: u32) {
        assert_eq!(part_b(input), expected);
    }
}
