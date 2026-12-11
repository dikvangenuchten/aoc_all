use std::fmt::Display;
use std::collections::HashSet;

pub fn solve_day(input_file: &str) -> (usize, u32) {
    let mut parsed = parse(input_file);
    let a = part_a(&mut parsed);
    let b = part_b(&mut parsed);
    (a, b)
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub enum Tile {
    Horizontal,
    Vertical,
    Block,
    Damaged,
    CornerUR,
    CornerUL,
    CornerDR,
    CornerDL,
}

impl Tile {
    fn from_char(t: char) -> Self {
        match t {
            '#' => Tile::Block,
            '.' => Tile::Damaged,
            '|' => Tile::Vertical,
            '-' => Tile::Horizontal,
            'F' => Tile::CornerDR,
            '7' => Tile::CornerDL,
            'L' => Tile::CornerUR,
            'J' => Tile::CornerUL,
            _ => panic!("Unknown tile character: {}", t),
        }
    }

    fn price(self) -> usize {
        match self {
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::Block => 0,
            Tile::Damaged => 0,
            Tile::CornerUR => 11,
            Tile::CornerUL => 13,
            Tile::CornerDR => 5,
            Tile::CornerDL => 7,
        }
    }
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Tile::Horizontal => "-",
            Tile::Vertical => "|",
            Tile::Block => "#",
            Tile::Damaged => ".",
            Tile::CornerUR => "└",
            Tile::CornerUL => "┘",
            Tile::CornerDR => "┌",
            Tile::CornerDL => "┐",
        };
        write!(f, "{}", s)
    }
}

pub fn part_a(tiles: &mut [Vec<Tile>]) -> usize {
    let mut changed = true;
    while changed {
        changed = false;
        for i in 0..tiles.len() {
            for j in 0..tiles[i].len() {
                if tiles[i][j] != Tile::Damaged {
                    continue
                }
                let mut options: HashSet<Tile> = HashSet::from([
                    Tile::Horizontal,
                    Tile::Vertical,
                    Tile::CornerUR,
                    Tile::CornerUL,
                    Tile::CornerDR,
                    Tile::CornerDL,
                    ]);
                    if let Some(left) = tiles[i].get(j.wrapping_sub(1))  && [Tile::CornerUL, Tile::CornerDL, Tile::Horizontal].contains(left) {
                        options.remove(&Tile::Vertical);
                        options.remove(&Tile::CornerUR);
                        options.remove(&Tile::CornerDR);
                    }
                    if let Some(right) = tiles[i].get(j  + 1)  && [Tile::CornerUR, Tile::CornerDR, Tile::Horizontal].contains(right) {
                        options.remove(&Tile::Vertical);
                        options.remove(&Tile::CornerUL);
                        options.remove(&Tile::CornerDL);
                    }
                    if let Some(up) = tiles.get(i.wrapping_sub(1)).and_then(|r| r.get(j))  && [Tile::CornerUR, Tile::CornerDR, Tile::Horizontal].contains(up) {
                        options.remove(&Tile::Horizontal);
                        options.remove(&Tile::CornerUR);
                        options.remove(&Tile::CornerUL);
                    }            
                    if let Some(down) = tiles.get(i  + 1).and_then(|r| r.get(j))  && [Tile::CornerUR, Tile::CornerDR, Tile::Horizontal].contains(down) {
                        options.remove(&Tile::Horizontal);
                    options.remove(&Tile::CornerDL);
                    options.remove(&Tile::CornerDR);
                }
                if options.len() == 1 {
                    changed = true;
                    let tile = *options.iter().next().unwrap();
                    tiles[i][j] = tile;
                    println!("Tile at ({}, {}) set to {}", i, j, tile);
                }
            }
        }
    }

    let mut cost = 0;
    for i in 0..tiles.len() {
        for j in 0..tiles[i].len() {
            print!("{}", tiles[i][j]);
            cost += tiles[i][j].price() + 1000 * i + j;
        }
        println!();
    }
    cost
}

pub fn part_b(_input: &mut [Vec<Tile>]) -> u32 {
    0
}

fn parse(input: &str) -> Vec<Vec<Tile>> {
    input.trim().lines().map(|line| line.chars().map(|t| Tile::from_char(t)).collect::<Vec<_>>()).collect::<Vec<_>>()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::days::read_test_day_input;
    use rstest::rstest;

    #[rstest]
    fn test_part_a() {
        let input_file = read_test_day_input("09");
        let parsed = parse(&input_file);
        assert_eq!(part_a(&mut parsed.clone()), 1853455);
    }

    #[rstest]
    fn test_part_b() {
        let input_file = read_test_day_input("09");
        let parsed = parse(&input_file);
        assert_eq!(part_b(&mut parsed.clone()), 0);
    }
}
