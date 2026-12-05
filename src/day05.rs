use std::collections::HashSet;
use std::str::FromStr;
use itertools::Itertools;
use crate::day05::Button::*;
use crate::utils::{read_file, ErrorMsg};

static SAMPLE: &str = "inputs/day05_sample.txt";
static ACTUAL: &str = "inputs/day05.txt";

enum Button {
    Digit(u32),
    Mul(u32),
    Div(u32),
    Replace(u32, u32),
    Oct
}

impl FromStr for Button {
    type Err = ErrorMsg;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let chars = s.chars().collect_vec();
        if chars[0] != '[' || chars[s.len() - 1] != ']' {
            Err(ErrorMsg { wrapped: format!("{} is not a valid button", s) })
        } else if chars[1] == '*' && let Some(c) = chars[2].to_digit(10) {
            Ok(Mul(c))
        } else if chars[1] == '/' && let Some(c) = chars[2].to_digit(10) {
            Ok(Div(c))
        } else if s == "[oct]" {
            Ok(Oct)
        } else if s == "[bksp]" {
            Ok(Div(10))
        } else if chars[2] == '-' && chars[3] == '>' && let Some(a) = chars[1].to_digit(10) && let Some(b) = chars[4].to_digit(10) {
            Ok(Replace(a, b))
        } else if let Some(c) = chars[1].to_digit(10) {
            Ok(Digit(c))
        } else {
            Err(ErrorMsg { wrapped: format!("{} is not a valid button", s) })
        }
    }
}

fn explore_all_options(actual: bool, limit: Option<u32>) -> Result<String, ErrorMsg> {
    let buttons: Vec<Button> = read_file(if actual {ACTUAL} else {SAMPLE})?
        .trim()
        .split_ascii_whitespace()
        .map(|x| x.parse::<Button>())
        .collect::<Result<Vec<Button>, ErrorMsg>>()?;

    let mut this_round: HashSet<u32> = HashSet::new();
    let mut next_round: HashSet<u32> = HashSet::new();
    let mut all_seen: HashSet<u32> = HashSet::new();
    this_round.insert(0);
    all_seen.insert(0);

    let mut depth = 0;
    while !this_round.is_empty() && limit.map(|l| depth < l).unwrap_or(true) {
        for num in this_round.into_iter() {
            for button in buttons.iter() {
                let new_num = match button {
                    Digit(d) => num * 10 + d,
                    Mul(d) => num * d,
                    Div(d) => num / d,
                    Replace(a, b) => {
                        if num == 0 {
                            if *a == 0 { *b } else { 0 }
                        } else {
                            let mut res = num;
                            for d in 0..=num.ilog10() {
                                let fac = 10u32.pow(d);
                                let original = (num / fac) % 10;
                                if original == *a {
                                    res = res + b * fac - original * fac;
                                }
                            }
                            res
                        }
                    }
                    Oct => format!("{num:o}").parse()?
                };
                if new_num < 10000 && all_seen.insert(new_num) {
                    next_round.insert(new_num);
                }
            }
        }
        (this_round, next_round) = (next_round, HashSet::new());
        depth += 1;
    }

    Ok(all_seen.iter().sum::<u32>().to_string())
}

pub fn run_part_1(actual: bool) -> Result<String, ErrorMsg> {
    explore_all_options(actual, Some(3))
}

pub fn run_part_2(actual: bool) -> Result<String, ErrorMsg> {
    explore_all_options(actual, None)
}
