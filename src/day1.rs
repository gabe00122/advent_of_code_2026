use std::{error::Error, fs};

use rustc_hash::FxHashMap;

fn puzzle_input() -> Result<Vec<i64>, Box<dyn Error>> {
    let data = fs::read_to_string("input/day1.txt")?
        .lines()
        .map(|line| line.parse::<i64>())
        .collect::<Result<Vec<i64>, _>>()?;

    Ok(data)
}

fn solve(data: &[i64], reverse: bool) -> i64 {
    let mut counts: FxHashMap<i64, i64> = FxHashMap::default();
    for &d in data {
        *counts.entry(d).or_default() += 1;
    }

    let mut count_pairs: Vec<(i64, i64)> = counts.into_iter().collect();
    count_pairs.sort_unstable_by_key(|(_, count)| if reverse { -*count } else { *count });
    count_pairs.iter().take(3).map(|(key, _)| *key).product()
}

pub fn run() -> Result<(), Box<dyn Error>> {
    let data = puzzle_input()?;

    println!("part1: {}", solve(&data, true));
    println!("part2: {}", solve(&data, false));
    Ok(())
}
