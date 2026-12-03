use std::collections::HashMap;
use itertools::Itertools;
use crate::utils;
use crate::utils::*;

static SAMPLE: &str = "inputs/day01_sample.txt";
static ACTUAL: &str = "inputs/day01.txt";

fn collect_occurrences(actual: bool) -> Result<HashMap<i16, i16>, ErrorMsg> {
    let mut occurrences: HashMap<i16, i16> = HashMap::new();

    let file = utils::read_file(if actual {ACTUAL} else {SAMPLE})?;
    let lines = file.trim()
        .split('\n')
        .collect::<Vec<&str>>();
    for line in lines {
        let id = line.trim().parse::<i16>()?;
        occurrences.entry(id).and_modify(|c| *c += 1).or_insert(1);
    }
    Ok(occurrences)
}

pub fn run_part_1(actual: bool) -> Result<String, ErrorMsg> {
    let occurrences = collect_occurrences(actual)?;
    let answer = occurrences.iter().sorted_by_key(|&(_, c)| -c).take(3).fold(1u32, |accum, (&id, _)| accum * id as u32);
    Ok(answer.to_string())
}

pub fn run_part_2(actual: bool) -> Result<String, ErrorMsg> {
    let occurrences = collect_occurrences(actual)?;
    let answer = occurrences.iter().sorted_by_key(|&(_, c)| c).take(3).fold(1u32, |accum, (&id, _)| accum * id as u32);
    Ok(answer.to_string())
}