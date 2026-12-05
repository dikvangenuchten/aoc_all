use anyhow::{Error, Result, anyhow};
use std::str::FromStr;

pub fn solve_day(input_file: &str) -> (u64, u64) {
    let (presents, trees) = parse(input_file).expect("Could not parse day 12");
    let a = part_a(&presents, &trees);
    // let b = part_b(&nodes);
    (a, 0)
}

fn part_a(presents: &[Present], trees: &[Tree]) -> u64 {
    trees.iter().filter(|t| t.fit(presents)).count().try_into().expect("Could not cast usize to u64")
}

fn parse(input_file: &str) -> Result<(Vec<Present>, Vec<Tree>)> {
    let mut presents = vec![];
    let mut trees = vec![];

    for line in input_file.split("\n\n") {
        if let Ok(present) = Present::from_str(line) {
            presents.push(present);
        } else {
            trees = line
                .trim()
                .lines()
                .map(|l| Tree::from_str(l))
                .collect::<Result<Vec<Tree>, Error>>()?;
        }
    }
    Ok((presents, trees))
}

struct Tree {
    w: u32,
    h: u32,
    presents: Vec<u32>,
}

impl Tree {
    fn fit(self: &Self, presents: &[Present]) -> bool {
        let tot_space = self
            .presents
            .iter()
            .enumerate()
            .map(|(i, n)| presents[i].squares * n)
            .sum::<u32>();
        tot_space <= self.w * self.h
    }
}

impl FromStr for Tree {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (shape, presents) = s.split_once(':').ok_or(anyhow!("Could not parse {s}"))?;
        let (w, h) = shape
            .split_once('x')
            .ok_or(anyhow!("Could not parse {s}"))?;

        Ok(Tree {
            w: w.parse()?,
            h: h.parse()?,
            presents: presents
                .trim()
                .split(' ')
                .map(|s| s.parse::<u32>())
                .collect::<Result<Vec<u32>, _>>()?,
        })
    }
}

struct Present {
    idx: u32,
    squares: u32,
}

impl FromStr for Present {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Ok((idx, shape)) = s.split_once(':').ok_or(format!("Could not parse: {s}")) {
            return Ok(Present {
                idx: idx.parse()?,
                squares: shape.chars().filter(|c| c == &'#').count().try_into()?,
            });
        }
        Err(anyhow!("Could not parse: {s}"))
    }
}
