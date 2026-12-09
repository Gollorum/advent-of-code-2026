use std::collections::{HashMap, HashSet};
use std::str::FromStr;
use itertools::Itertools;
use lazy_static::lazy_static;
use regex::Regex;
use crate::day07::Calculation::*;
use crate::utils::{read_file, ErrorMsg};

static SAMPLE: &str = "inputs/day07_sample.txt";
static ACTUAL: &str = "inputs/day07.txt";

lazy_static! {
    static ref AT_INSTRUCTION_REGEX: Regex = Regex::new(r"([A-Z]+) is at \+?(-?\d+),\+?(-?\d+)").unwrap();
    static ref OFFSET_INSTRUCTION_REGEX: Regex = Regex::new(r"([A-Z]+) is \+?(-?\d+),\+?(-?\d+) from ([A-Z]+)").unwrap();
    static ref BETWEEN_INSTRUCTION_REGEX: Regex = Regex::new(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap();
}

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
enum Calculation {
    At(i32, i32),
    Offset(String, i32, i32),
    Between(String, String),
    After(String, String)
}

#[derive(Clone, Debug)]
struct Instruction(String, Calculation);

impl FromStr for Instruction {
    type Err = ErrorMsg;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(captures) = AT_INSTRUCTION_REGEX.captures(s.trim()) {
            Ok(Instruction(
                captures[1].to_string(),
                At(captures[2].parse()?, captures[3].parse()?)))
        } else if let Some(captures) = OFFSET_INSTRUCTION_REGEX.captures(s.trim()) {
            Ok(Instruction(
                captures[1].to_string(),
                Offset(captures[4].to_string(), captures[2].parse()?, captures[3].parse()?)))
        } else if let Some(captures) = BETWEEN_INSTRUCTION_REGEX.captures(s.trim()) {
            Ok(Instruction(
                captures[1].to_string(),
                Between(captures[2].to_string(), captures[3].to_string())))
        } else {
            Err(ErrorMsg{wrapped: format!("{} is not a valid instruction", s)})
        }
    }
}

fn find(target: String, actual: bool) -> Result<String, ErrorMsg> {
    let mut instructions = read_file(if actual {ACTUAL} else {SAMPLE})?
        .trim()
        .split('\n')
        .map(|l| l.trim().parse::<Instruction>().map(|i| (i.0, HashSet::from([i.1]))))
        .collect::<Result<HashMap<String, HashSet<Calculation>>, ErrorMsg>>()?;

    for (a, c) in instructions.clone().iter().flat_map(|(a, c)| c.iter().map(move |c| (a.clone(), c.clone()))) {
        match c {
            Offset(b, x, y) => {
                instructions.entry(b).or_insert(HashSet::new()).insert(Offset(a, -x, -y));
            },
            Between(c, d) => {
                instructions.entry(c.clone()).or_insert(HashSet::new()).insert(After(d.to_string(), a.to_string()));
                instructions.entry(d).or_insert(HashSet::new()).insert(After(c.to_string(), a.to_string()));
            },
            _ => ()
        }
    }

    let mut to_resolve = vec![target.clone()];
    let mut scheduled = HashSet::new();
    scheduled.insert(target.clone());

    let mut solved = HashMap::new();

    fn schedule(t: String, scheduled: &mut HashSet<String>, to_resolve: &mut Vec<String>) -> bool {
        if scheduled.insert(t.clone()) {
            to_resolve.insert(0, t);
            true
        } else {
            false
        }
    }

    while let Some(t) = to_resolve.pop() {
        let foo = instructions.iter().filter(|e| to_resolve.contains(e.0)).map(|e|(e.0.clone(), e.1.clone())).collect::<HashMap<String, HashSet<Calculation>>>();
        for c in instructions[&t].clone() {
            match c {
                At(x, y) => {
                    *instructions.get_mut(&t).unwrap() = HashSet::from([At(x, y)]);
                    if t == target {
                        return Ok(format!("{},{}", x, y))
                    } else {
                        solved.insert(t.clone(), (x, y));
                        break;
                    }
                },
                Offset(prev, x, y) => {
                    if let Some((other_x, other_y)) = solved.get(&prev) {
                        *instructions.get_mut(&t).unwrap() = HashSet::from([At(other_x + x, other_y + y)]);
                        solved.insert(t.clone(), (other_x + x, other_y + y));
                        break;
                    } else {
                        for c2 in instructions[&prev].clone() {
                            match c2 {
                                At(_, _) => {}
                                Offset(n, x1, y1) => {
                                    instructions.get_mut(&t).unwrap().insert(Offset(n.clone(), x1 + x, y1 + y));
                                    instructions.get_mut(&n).unwrap().insert(Offset(t.clone(), -x1 - x, -y1 - y));
                                }
                                Between(_,_) => {}
                                After(_,_) => {}
                            }
                        }
                        schedule(prev, &mut scheduled, &mut to_resolve);
                    }
                },
                Between(a, b) => {
                    let loc_0 = solved.get(&a);
                    let loc_1 = solved.get(&b);
                    if let Some((x0, y0)) = loc_0 && let Some((x1, y1)) = loc_1 {
                        *instructions.get_mut(&t).unwrap() = HashSet::from([At((x0 + x1) / 2, (y0 + y1) / 2)]);
                        solved.insert(t.clone(), ((x0 + x1) / 2, (y0 + y1) / 2));
                        break;
                    }
                    if loc_0 == None {
                        schedule(a, &mut scheduled, &mut to_resolve);
                    }
                    if loc_1 == None {
                        schedule(b, &mut scheduled, &mut to_resolve);
                    }
                }
                After(a, b) => {
                    let loc_0 = solved.get(&a);
                    let loc_1 = solved.get(&b);
                    if let Some((x0, y0)) = loc_0 && let Some((x1, y1)) = loc_1 {
                        *instructions.get_mut(&t).unwrap() = HashSet::from([At(2 * x1 - x0, 2 * y1 - y0)]);
                        solved.insert(t.clone(), (2 * x1 - x0, 2 * y1 - y0));
                        break;
                    }
                    if loc_0 == None {
                        schedule(a.clone(), &mut scheduled, &mut to_resolve);
                    }
                    if let Some((x, y)) = loc_1 {
                        instructions.get_mut(&t).unwrap().insert(Offset(a.clone(), 2 * x, 2 * y));
                        instructions.get_mut(&a).unwrap().insert(Offset(t.clone(), -2 * x, -2 * y));
                    } else {
                        for c2 in instructions[&t].clone() {
                            match c2 {
                                At(_, _) => {}
                                Offset(n, x, y) => {
                                    if b == n {
                                        instructions.get_mut(&b).unwrap().insert(Offset(a.clone(), x, y));
                                        instructions.get_mut(&a).unwrap().insert(Offset(b.clone(), -x, -y));
                                    }
                                }
                                Between(_,_) => {}
                                After(a,b) => {}
                            }
                        }
                        schedule(b, &mut scheduled, &mut to_resolve);
                    }
                }
            }
        }
        if !solved.contains_key(&t) {
            to_resolve.insert(0, t);
        }
    }

    Ok(format!("{:?}", instructions[&target]))
}

pub fn run_part_1(actual: bool) -> Result<String, ErrorMsg> {
    find("SHOVEL".to_string(), actual)
}
pub fn run_part_2(actual: bool) -> Result<String, ErrorMsg> {
    find("X".to_string(), actual)
}