use std::cmp::min;
use crate::utils::{read_file, ErrorMsg};

static SAMPLE: &str = "inputs/day03_sample.txt";
static ACTUAL: &str = "inputs/day03.txt";

fn parse_map(actual: bool) -> Result<Vec<Vec<bool>>, ErrorMsg> {
    Ok(read_file(if actual {ACTUAL} else {SAMPLE})?
        .split("\n")
        .map(|line|
            line.chars()
                .map(|c| c == '#')
                .collect())
        .collect())
}

pub fn run_part_1(actual: bool) -> Result<String, ErrorMsg> {
    let map = parse_map(actual)?;
    let mut square_count = 0;
    for y_min in 0..(map.len() - 1) {
        for x_min in 0..(map[y_min].len() - 1) {
            if !map[y_min][x_min] {
                continue;
            }

            let space = min(map.len() - y_min, map[y_min].len() - x_min);
            for size in 1..space {
                let x_max = x_min + size;
                let y_max = y_min + size;
                if map[y_max][x_min] && map[y_min][x_max] && map[y_max][x_max] {
                    square_count += 1;
                }
            }
        }
    }

    Ok(square_count.to_string())
}

pub fn run_part_2(actual: bool) -> Result<String, ErrorMsg> {
    let map = parse_map(actual)?;
    let mut square_count = 0;
    let max_size = map.len() as isize;
    for y0 in 0..map.len() {
        for x0 in 0..map[y0].len() {
            if !map[y0][x0] {
                continue;
            }

            for y1 in 0..map.len() {
                let dy = y1 as isize - y0 as isize;
                let x3 = x0 as isize - dy;
                if x3 < 0 || x3 >= max_size {
                    continue;
                }

                for x1 in 0..map[y1].len() {
                    if y1 == y0 && x1 == x0 {
                        continue;
                    }

                    if !map[y1][x1] {
                        continue;
                    }

                    let dx = x1 as isize - x0 as isize;

                    let x2 = x1 as isize - dy;
                    let y2 = y1 as isize + dx;
                    let y3 = y0 as isize + dx;

                    if x2 < 0 || y2 < 0 || y3 < 0 || x2 >= max_size || y2 >= max_size || y3 >= max_size {
                        continue;
                    }

                    if map[y2 as usize][x2 as usize] && map[y3 as usize][x3 as usize] {
                        square_count += 1;
                    }
                }
            }
        }
    }

    Ok((square_count / 4).to_string())
}
