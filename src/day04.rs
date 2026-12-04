use std::cmp::min;
use itertools::Itertools;
use crate::utils::{read_file, ErrorMsg};

static SAMPLE: &str = "inputs/day04_sample.txt";
static ACTUAL: &str = "inputs/day04.txt";

fn find_min_instructions(code: Vec<char>) -> Result<usize, ErrorMsg> {
    for len in 1..=code.len() {
        let mut instructions = code.iter().take(len).cloned().collect_vec();
        let mut is_success = true;
        for i in len..code.len() {
            let i_i = i % len;
            if instructions[i_i] == '?' {
                instructions[i_i] = code[i]
            } else if code[i] != '?' && instructions[i_i] != code[i] {
                is_success = false;
                break;
            }
        }
        if is_success {
            return Ok(len);
        }
    }
    Err(ErrorMsg::new("No instruction found."))
}

pub fn run_part_1(actual: bool) -> Result<String, ErrorMsg> {
    let codes = read_file(if actual {ACTUAL} else {SAMPLE})?
        .trim()
        .split("\n")
        .map(|s| s.trim().chars().collect::<Vec<char>>())
        .collect_vec();
    let mut sum = 0;

    for code in codes {
        sum += find_min_instructions(code)?;
    }
    Ok(sum.to_string())
}

pub fn run_part_2(actual: bool) -> Result<String, ErrorMsg> {
    let code = read_file(if actual {ACTUAL} else {SAMPLE})?
        .trim()
        .replace("\n", "")
        .replace("\r", "")
        .chars()
        .collect::<Vec<char>>();

    Ok(find_min_instructions(code)?.to_string())
}
