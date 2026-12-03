use std::collections::HashMap;
use itertools::Itertools;
use crate::utils;
use crate::utils::*;

static SAMPLE: &str = "inputs/day02_sample.txt";
static ACTUAL: &str = "inputs/day02.txt";

static ORDER: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn index_for(c: char) -> Result<usize, ErrorMsg> {
    ORDER.iter()
        .find_position(|&&x| x == c)
        .map(|x| x.0)
        .ok_or_else(|| ErrorMsg{wrapped: format!("Invalid char: {}", c)})
}

fn run_program(chars: Vec<char>) -> Result<usize, ErrorMsg> {
    let mut pos = 0;
    for c in chars {
        let cur = pos % 6;
        let next = index_for(c)?;

        if cur < next {
            pos += next - cur
        } else {
            pos += 6 + next - cur;
        }
    }
    Ok(pos)
}

pub fn run_part_1(actual: bool) -> Result<String, ErrorMsg> {
    let program = read_file(if actual {ACTUAL} else {SAMPLE})?;
    let pos = run_program(program.chars().collect_vec())?;
    Ok(pos.to_string())
}

pub fn run_part_2(actual: bool) -> Result<String, ErrorMsg> {
    let program = read_file(if actual {ACTUAL} else {SAMPLE})?;

    let first_char = index_for(program.chars().next().unwrap())?;
    let mut counts: [usize; 6] = [0,0,0,0,0,0];
    for c in program.chars() {
        counts[index_for(c)?] += 1;
    }

    let mut pos = 0;
    let mut cur = first_char;
    for next in (0..=first_char).rev().chain(((first_char + 1)..6).rev()) {
        let c = counts[next];
        if c == 0 {
            continue;
        }
        if cur < next {
            pos += next - cur
        } else {
            pos += 6 + next - cur;
        }
        if c == 1 {
            continue;
        }
        pos += 6 * (counts[next] - 1);
        cur = next;
    }

    Ok(pos.to_string())
}