pub fn solve_day(input_file: &str) -> (u32, u32) {
    let parsed = parse(input_file);
    let a = part_a(parsed);
    let b = part_b(parsed);
    (a, b)
}

pub fn part_a(_input: &str) -> u32 {
    0
}

pub fn part_b(_input: &str) -> u32 {
    0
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
        assert_eq!(part_a(parsed), 0);
    }

    #[rstest]
    fn test_part_b() {
        let input_file = read_test_day_input("01");
        let parsed = parse(&input_file);
        assert_eq!(part_b(parsed), 0);
    }
}
