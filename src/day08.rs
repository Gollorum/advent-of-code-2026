use itertools::Itertools;
use substring::Substring;
use crate::utils::{read_file, ErrorMsg};

static SAMPLE: &str = "inputs/day08_sample.txt";
static ACTUAL: &str = "inputs/day08.txt";

fn e(x: u64) -> u64 {
    (x + 1) * x / 2
}

fn i(x: u64) -> u64 {
    ((0.25 + 2.0 * x as f32).sqrt() - 0.5).ceil() as u64
}

fn j(x: u64) -> u64 {
    let y = i(x);
    2 * i(x) + e(y - 1) - x
}

fn f(x: u64, seed: &Vec<char>) -> char {
    if x <= seed.len() as u64 {
        seed[(x - 1) as usize]
    } else {
        f(j(x - seed.len() as u64), seed)
    }
}

fn read_input(actual: bool) -> Result<(Vec<char>, u64, u64), ErrorMsg> {
    let input = read_file(if actual { ACTUAL } else { SAMPLE })?
        .trim()
        .split("\n")
        .map(|s| s.trim().to_string())
        .collect_vec();

    let seed = input[0].chars().skip("Seed: ".len()).collect_vec();
    let start = input[1].substring("Password start: ".len(), input[1].len()).parse::<u64>()?;
    let length = input[2].substring("Password length: ".len(), input[2].len()).parse::<u64>()?;

    Ok((seed, start, length))
}

pub fn run_part_1(actual: bool) -> Result<String, ErrorMsg> {
    let (seed, start, length) = read_input(actual)?;

    Ok((start..(start + length)).map(|i|f(i, &seed)).join(""))
}

pub fn run_part_2(actual: bool) -> Result<String, ErrorMsg> {
    let (seed, mut start, length) = read_input(actual)?;

    start += 100000000000000;

    Ok((start..(start + length)).map(|i|f(i, &seed)).join(""))
}