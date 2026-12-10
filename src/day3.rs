use std::{error::Error, fs};

use itertools::iproduct;

struct PuzzleMap {
    data: Vec<bool>,
    width: usize,
    height: usize,
}

fn puzzle_input() -> Result<PuzzleMap, Box<dyn Error>> {
    let lines: Vec<Vec<char>> = fs::read_to_string("input/day3.txt")?
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    let width = lines[0].len();
    let height = lines.len();

    let data: Vec<bool> = lines
        .iter()
        .flat_map(|line| line.iter().map(|&c| c == '#'))
        .collect();

    Ok(PuzzleMap {
        data,
        height,
        width,
    })
}

impl PuzzleMap {
    fn is_tree(&self, x: usize, y: usize) -> bool {
        x < self.width && y < self.height && self.data[x + y * self.width]
    }

    fn is_square(&self, x0: usize, y0: usize, x1: usize, y1: usize) -> bool {
        let delta_y = y1 - y0;
        let delta_x = x1 - x0;

        self.is_tree(x0, y0)
            && self.is_tree(x1, y1)
            && self.is_tree(x1 + delta_y, y1 - delta_x)
            && self.is_tree(x0 + delta_y, y0 - delta_x)
    }

    fn count_squares(&self, x0: usize, y0: usize, allow_rotation: bool) -> usize {
        if self.is_tree(x0, y0) {
            let x_range = x0..if allow_rotation { self.width } else { x0 + 1 };
            iproduct!(x_range, y0 + 1..self.height)
                .filter(|&(x1, y1)| self.is_square(x0, y0, x1, y1))
                .count()
        } else {
            0
        }
    }
}

fn solve(data: &PuzzleMap, allow_rotation: bool) -> usize {
    iproduct!(0..data.width, 0..data.height)
        .map(|(x, y)| data.count_squares(x, y, allow_rotation))
        .sum()
}

pub fn run() -> Result<(), Box<dyn Error>> {
    let data = puzzle_input()?;
    println!("part1: {}", solve(&data, false));
    println!("part2: {}", solve(&data, true));
    Ok(())
}
