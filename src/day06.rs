use std::cmp::{max, min};
use std::collections::{HashMap, HashSet};
use std::num::ParseIntError;
use itertools::Itertools;
use crate::utils::{read_file, ErrorMsg};
use lazy_static::lazy_static;
use regex::Regex;
use crate::day06::World::*;

static SAMPLE: &str = "inputs/day06_sample.txt";
static ACTUAL: &str = "inputs/day06.txt";

lazy_static! {
    static ref MAPPING_REGEX: Regex = Regex::new(r"([0-9]+)-(.*)").unwrap();
}

fn parse_edge(s: &str) -> Result<(u16, HashSet<u16>), ErrorMsg> {
    let captures = MAPPING_REGEX.captures(s.trim()).ok_or(ErrorMsg{wrapped:format!("Failed to capture edge regex in {s}")})?;
    let first = captures[1].parse()?;
    let others = captures[2].split(",")
        .map(|x| x.parse::<u16>())
        .collect::<Result<HashSet<u16>, ParseIntError>>()?;
    Ok((first, others))
}

#[derive(Clone, Debug)]
enum World {
    XFixed(i32, (i32, i32)),
    YFixed((i32, i32), i32),
}

impl World {
    fn intersect(&self, other: &World) -> Option<World> {
        match self {
            XFixed(x, y) => match other {
                XFixed(other_x, other_y) => {
                    if *x != *other_x || y.0 > other_y.1 || y.1 < other_y.0 {
                        None
                    } else{
                        Some(XFixed(*x, (max(y.0, other_y.0), min(y.1, other_y.1))))
                    }
                },
                YFixed(other_x, other_y) =>
                    if *x >= other_x.0 && *x <= other_x.1 && y.0 <= *other_y && y.1 >= *other_y {
                        Some(XFixed(*x, (*other_y,*other_y)))
                    } else {
                        None
                    }
            },
            YFixed(x, y) => match other {
                XFixed(_, _) => other.intersect(self),
                YFixed(other_x, other_y) => {
                    if *y != *other_y || x.0 > other_x.1 || x.1 < other_x.0 {
                        None
                    } else{
                        Some(YFixed((max(x.0, other_x.0), min(x.1, other_x.1)), *y))
                    }
                },
            }
        }
    }
}

pub fn run_part_1(actual: bool) -> Result<String, ErrorMsg> {
    let edges_input = read_file(if actual {ACTUAL} else {SAMPLE})?
        .trim()
        .split('\n')
        .map(parse_edge)
        .collect::<Result<Vec<(u16, HashSet<u16>)>, ErrorMsg>>()?;
    let mut all_edges: HashMap<u16, HashSet<u16>> = HashMap::new();
    for (from, to) in edges_input {
        for &t in to.iter() {
            all_edges.entry(t).or_insert(HashSet::new()).insert(from);
        }
        all_edges.entry(from)
            .and_modify(|e|
                for t in to.iter() {
                    e.insert(*t);
                })
            .or_insert(to);
    }
    let mut rim = all_edges.iter()
        .filter(|i| i.1.len() < 4)
        .map(|i| *i.0)
        .collect_vec();
    let mut shell_of = vec![0; all_edges.iter().map(|i| *i.0).max().unwrap() as usize + 1];
    let mut shell = 1;
    for r in rim.iter() {
        shell_of[*r as usize] = shell;
    }
    while rim.len() > 1 {
        shell += 1;
        let mut next_rim = Vec::new();
        for r in rim {
            for t in all_edges[&r].iter() {
                if shell_of[*t as usize] == 0 {
                    shell_of[*t as usize] = shell;
                    next_rim.push(*t);
                }
            }
        }
        rim = next_rim;
    }

    let center_id = rim[0];

    println!("Center Id: {}", center_id);

    let target_coords = if actual { 2026 } else { 7 };

    println!("Center shell: {}, target shell: {}", shell_of[center_id as usize], shell_of[target_coords as usize]);

    let fix_coords = if actual {
        [(47,30),(29,59),(56,35)]
    } else {
        [(11,20),(10,22),(12,20)]
    };

    let center_coord_worlds = (1..=3).map(|id| {
        let my_coords = fix_coords[id-1];
        let distance = target_coords - shell_of[id];
        let options = ((
            my_coords.0 - distance,
            my_coords.0 + distance
        ), (
            my_coords.1 - distance,
            my_coords.1 + distance
        ));
        vec![
            XFixed(options.0.0, options.1),
            XFixed(options.0.1, options.1),
            YFixed(options.0, options.1.0),
            YFixed(options.0, options.1.1),
        ]
    }).reduce(|options_a, options_b| options_a.iter()
        .flat_map(|a| options_b.iter()
            .filter_map(|b| a.intersect(b)))
        .collect());
    // let center_coords = (1..=3).map(|id| {
    //     let my_coords = fix_coords[id-1];
    //     let distance = shell - shell_of[id];
    //     (
    //         (
    //             my_coords.0 - distance,
    //             my_coords.0 + distance
    //         ), (
    //             my_coords.1 - distance,
    //             my_coords.1 + distance
    //         )
    //     )
    // }).reduce(|a, b| (
    //     (
    //         max(a.0.0, b.0.0),
    //         min(a.0.1, b.0.1)
    //     ), (
    //         max(a.1.0, b.1.0),
    //         min(a.1.1, b.1.1)
    //     ))
    // ).unwrap();

    Ok(format!("CenterCoords: {:?}", center_coord_worlds))
}

pub fn run_part_2(actual: bool) -> Result<String, ErrorMsg> {
    // let edges_input = read_file(if actual {ACTUAL} else {SAMPLE})?
    //     .trim()
    //     .split('\n')
    //     .map(parse_edge)
    //     .collect::<Result<Vec<(u16, HashSet<u16>)>, ErrorMsg>>()?;
    // let mut all_edges: HashMap<u16, HashSet<u16>> = HashMap::new();
    // for (from, to) in edges_input {
    //     for &t in to.iter() {
    //         all_edges.entry(t).or_insert(HashSet::new()).insert(from);
    //     }
    //     all_edges.entry(from)
    //         .and_modify(|e|
    //             for t in to.iter() {
    //                 e.insert(*t);
    //             })
    //         .or_insert(to);
    // }
    // 
    // let n = all_edges.len().isqrt();
    // let mut id_by_raw = Vec::new();
    // let mut raw_coords_by_id = vec![None; *all_edges.keys().max().unwrap() as usize];
    // let mut next_corner = *all_edges.iter()
    //     .find(|e| e.1.len() == 2)
    //     .unwrap().0;
    // for x in 0..n {
    //     let mut col = vec![next_corner];
    //     raw_coords_by_id[next_corner as usize] = Some((x, 0));
    //     let mut last = next_corner;
    //     for y in 0..n {
    //         let next = *all_edges[&last].iter().find(|t| raw_coords_by_id[**t as usize] == None).unwrap();
    //     }
    // }

    Err(ErrorMsg::new("Nothing"))
}