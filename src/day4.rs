use std::fs;

use anyhow::Result;

fn puzzle_input() -> Result<Vec<Vec<char>>> {
    let data: Vec<Vec<char>> = fs::read_to_string("input/day4.txt")?
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.chars().collect())
        .collect();

    Ok(data)
}

fn test_size(data: &[char], size: usize) -> bool {
    let mut buffer = vec!['?'; size];

    for (i, c) in data.iter().copied().enumerate() {
        let b = &mut buffer[i % size];

        if c == '?' {
            continue;
        }
        if *b != c && *b != '?' {
            return false;
        }
        *b = c;
    }

    true
}

fn find_size(data: &[char]) -> usize {
    for size in 1..data.len() {
        if test_size(data, size) {
            return size;
        }
    }

    return data.len();
}

fn part1(data: &Vec<Vec<char>>) -> usize {
    data.iter().map(|line| find_size(line)).sum()
}

fn part2(data: &Vec<Vec<char>>) -> usize {
    let flattened: Vec<char> = data.into_iter().flatten().copied().collect();
    find_size(&flattened)
}

pub fn run() -> Result<()> {
    let data = puzzle_input()?;

    println!("part1: {}", part1(&data));
    println!("part2: {}", part2(&data));

    Ok(())
}
