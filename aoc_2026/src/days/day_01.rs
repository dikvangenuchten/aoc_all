use std::collections::{BinaryHeap, HashMap};

pub fn solve_day(input_file: &str) -> (u32, u32) {
    let parsed = parse(input_file);
    let a = part_a(parsed);
    let b = part_b(parsed);
    (a, b)
}

pub fn part_a(input: &str) -> u32 {
    let mut map: BinaryHeap<(u32, u32)> = input
        .trim()
        .split('\n')
        .map(|n: &str| n.parse::<u32>().unwrap())
        .fold(
            HashMap::<u32, u32>::with_capacity(1024),
            |mut h: HashMap<u32, u32>, n: u32| {
                *h.entry(n.to_owned()).or_default() += 1;
                h
            },
        )
        .iter()
        .map(|(k, v)| (*v, *k))
        .collect();
    let mut prod = 1;
    for _ in 0..3 {
        if let Some((_, v)) = map.pop() {
            prod *= v;
        } else {
            panic!("Could not pop")
        }
    }
    prod
}

pub fn part_b(input: &str) -> u32 {
    let mut map: BinaryHeap<(i32, u32)> = input
        .trim()
        .split('\n')
        .map(|n: &str| n.parse::<u32>().unwrap())
        .fold(
            HashMap::<u32, u32>::with_capacity(1024),
            |mut h: HashMap<u32, u32>, n: u32| {
                *h.entry(n.to_owned()).or_default() += 1;
                h
            },
        )
        .iter()
        .map(|(k, v)| (-(*v as i32), *k))
        .collect();
    let mut prod = 1;
    for _ in 0..3 {
        if let Some((_, v)) = map.pop() {
            prod *= v;
        } else {
            panic!("Could not pop")
        }
    }
    prod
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
    fn test_part_a() {
        let input_file = read_test_day_input("01");
        let parsed = parse(&input_file);
        assert_eq!(part_a(parsed), 186276);
    }

    #[rstest]
    fn test_part_b() {
        let input_file = read_test_day_input("01");
        let parsed = parse(&input_file);
        assert_eq!(part_b(parsed), 193050);
    }
}
