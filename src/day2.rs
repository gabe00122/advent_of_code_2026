use std::{cmp::Reverse, error::Error, fs};

fn puzzle_input() -> Result<Vec<char>, Box<dyn Error>> {
    let chars: Vec<char> = fs::read_to_string("input/day2.txt")?
        .chars()
        .filter(|c| *c != '\n')
        .collect();
    Ok(chars)
}

const PATTERN: [char; 6] = ['o', 'y', 'g', 'b', 'v', 'r'];

fn calc_distance(data: &[char]) -> i64 {
    let mut distance = 0;
    let mut iter = PATTERN.into_iter().cycle();

    for &goal in data {
        loop {
            let next = iter.next().unwrap();
            distance += 1;

            if next == goal {
                break;
            }
        }
    }

    distance
}

fn part2_sort(data: &[char]) -> Vec<char> {
    let mut data: Vec<char> = data.to_vec();
    data.sort_by_key(|d| Reverse(PATTERN.iter().position(|o| *o == *d)));

    data
}

pub fn run() -> Result<(), Box<dyn Error>> {
    let data = puzzle_input()?;
    println!("Part 1: {}", calc_distance(&data));

    let sorted_data = part2_sort(&data);
    println!("Part 2: {}", calc_distance(&sorted_data));

    Ok(())
}
