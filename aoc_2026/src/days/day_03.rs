pub fn solve_day(input_file: &str) -> (u32, u32) {
    let parsed = parse(input_file);
    let a = part_a(&parsed);
    let b = part_b(&parsed);
    (a, b)
}

pub fn part_a(input: &[Vec<char>]) -> u32 {
    let mut n = 0;
    for (i, line) in input.iter().enumerate() {
        for (j, tile) in line.iter().enumerate() {
            if tile == &'#' {
                let remaining = line.iter().skip(j + 1);
                for (k, other_tile) in remaining.enumerate() {
                    if other_tile == &'#' {
                        if let Some(bottom_line) = input.get(i + k + 1) {
                            if bottom_line[j] == '#' && bottom_line[j + k + 1] == '#' {
                                n += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    n
}

pub fn part_b(input: &[Vec<char>]) -> u32 {
    let mut n = 0;
    let i_len = input.len();
    let j_len = if i_len > 0 { input[0].len() } else { 0 };
    for (i, line) in input.iter().enumerate() {
        for (j, tile) in line.iter().enumerate() {
            if tile == &'#' {
                // Find all # in the quarter to right bottom
                for i_other in (i + 1)..i_len {
                    for j_other in j..j_len {
                        if input[i_other][j_other] == '#' {
                            let i_offset = i_other - i;
                            let j_offset = j_other - j;

                            if i_other >= j_offset && i >= j_offset {
                                let right_bottom_i = i_other - j_offset;
                                let right_bottom_j = j_other + i_offset;

                                let left_bottom_i = i - j_offset;
                                let left_bottom_j = j + i_offset;
                                if right_bottom_i < i_len
                                    && left_bottom_i < i_len
                                    && right_bottom_j < j_len
                                    && left_bottom_j < j_len
                                    && input[right_bottom_i][right_bottom_j] == '#'
                                    && input[left_bottom_i][left_bottom_j] == '#'
                                {
                                    n += 1
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    n
}

fn parse(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|line| line.chars().collect()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    use rstest::rstest;

    #[rstest]
    #[case("#...#\n.....\n.....\n.....\n#...#\n", 1)]
    #[case(".#..#\n.....\n.....\n.#..#\n.....", 1)]
    #[case(".....\n.....\n.##..\n.##..\n.....", 1)]
    #[case("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1)]
    #[case("#####\n#####\n#####\n#####\n#####", 30)]
    fn test_part_a(#[case] input: &str, #[case] n: u32) {
        let parsed = parse(input);
        assert_eq!(part_a(&parsed), n);
    }

    #[rstest]
    #[case("#...#\n.....\n.....\n.....\n#...#\n", 1)]
    #[case(".#...\n....#\n.....\n#....\n...#.\n", 1)]
    #[case("..#..\n.....\n#...#\n.....\n..#..\n", 1)]
    #[case("....#..\n.......\n#......\n.......\n......#\n.......\n..#....", 1)]
    #[case("#######\n#######\n#######\n#######\n#######\n#######\n#######", 196)]
    fn test_part_b(#[case] input: &str, #[case] n: u32) {
        let parsed = parse(input);
        assert_eq!(part_b(&parsed), n);
    }
}
