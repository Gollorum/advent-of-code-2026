use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashSet};
use std::fmt::{Display, Formatter, Write};
use std::ops::{Index, IndexMut};
use std::str::FromStr;
use itertools::Itertools;
use crate::day09::Trace::*;
use crate::day09::Tile::*;
use crate::day09::Dir::*;
use crate::utils::{read_file, ErrorMsg};

static SAMPLE: &str = "inputs/day09_sample.txt";
static ACTUAL: &str = "inputs/day09.txt";

#[derive(PartialEq, Eq, Clone, Debug)]
enum Trace { TR, DR, TL, DL, V, H }
#[derive(PartialEq, Eq, Clone)]
enum Tile { Blocked, Trace(Vec<Trace>) }

#[derive(PartialEq, Eq, Debug)]
enum Dir { T, D, L, R }

impl Dir {
    fn opposite(&self) -> Dir {
        match self {
            T => D,
            D => T,
            L => R,
            R => L
        }
    }

    fn is(&self, t: &Trace) -> bool {
        match self {
            T => *t == TL || *t == TR || *t == V,
            D => *t == DL || *t == DR || *t == V,
            L => *t == TL || *t == DL || *t == H,
            R => *t == TR || *t == DR || *t == H,
        }
    }
}

impl Trace {
    fn compatible(&self, other: &Tile, dir: Dir) -> bool {
        if dir.is(self) {
            if let Trace(options) = other {
                options.iter().any(|o| dir.opposite().is(o))
            } else {
                false
            }
        } else {
            if let Trace(options) = other {
                options.iter().any(|o| !dir.opposite().is(o))
            } else {
                true
            }
        }
    }

    fn cost(&self) -> u64 {
        match self {
            TR => 11,
            DR => 5,
            TL => 13,
            DL => 7,
            V => 2,
            H => 3
        }
    }

    fn valid_dir(&self) -> Dir {
        match self {
            TR => L,
            DR => L,
            TL => R,
            DL => R,
            V => T,
            H => R
        }
    }

}

#[derive(Clone)]
struct Map {
    tiles: Vec<Vec<Tile>>
}

impl Tile {
    fn parse(c: char) -> Result<Tile, ErrorMsg> {
        match c {
            '.' => Ok(Trace(vec![TL, TR, DL, DR, H, V])),
            '#' => Ok(Blocked),
            'L' => Ok(Trace(vec![TR])),
            'F' => Ok(Trace(vec![DR])),
            '7' => Ok(Trace(vec![DL])),
            'J' => Ok(Trace(vec![TL])),
            '-' => Ok(Trace(vec![H])),
            '|' => Ok(Trace(vec![V])),
            _ => Err(ErrorMsg{wrapped: format!("{:?} is not a valid tile", c)})
        }
    }

    fn to_char(&self) -> char {
        match self {
            Blocked => '#',
            Trace(t) if t.len() == 1 => match t[0] {
                TR => 'L',
                DR => 'F',
                DL => '7',
                TL => 'J',
                H => '-',
                V => '|'
            },
            Trace(t) if t.len() == 0 => 'X',
            _ => '.'
        }
    }
}

impl FromStr for Map {
    type Err = ErrorMsg;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let vecs = s.trim()
            .split("\n")
            .map(|s| s.trim().chars().map(Tile::parse).collect())
            .collect::<Result<Vec<Vec<Tile>>, ErrorMsg>>()?;
        Ok(Map { tiles: vecs })
    }
}

impl Map {

    fn init(actual: bool) -> Result<(Map, BinaryHeap<HeapEntry>, HashSet<(isize, isize)>), ErrorMsg> {
        let map = read_file(if actual { ACTUAL } else { SAMPLE })?
            .parse::<Map>()?;

        let mut dirty = BinaryHeap::new();
        let mut is_dirty = HashSet::new();
        let mut y = 0;
        for row in &map.tiles {
            let mut x = 0;
            for t in row {
                if let Trace(options) = t {
                    dirty.push(HeapEntry{coords: (y, x), certainty: options.len() as u8});
                    is_dirty.insert((y, x));
                }
                x += 1;
            }
            y += 1;
        }

        Ok((map, dirty, is_dirty))
    }

    fn solve_unambiguous(&mut self, mut dirty: BinaryHeap<HeapEntry>, mut is_dirty: HashSet<(isize, isize)>) -> Result<(), ErrorMsg> {
        while let Some(HeapEntry{coords: c, .. }) = dirty.pop() {
            is_dirty.remove(&c);
            let neighbors_c = [(c.0 + 1, c.1), (c.0 - 1, c.1), (c.0, c.1 + 1), (c.0, c.1 - 1)];
            let neighbors = [self[neighbors_c[0]].clone(), self[neighbors_c[1]].clone(), self[neighbors_c[2]].clone(), self[neighbors_c[3]].clone()];
            if let Trace(options) = &mut self[c] {
                let count = options.len();
                options.retain(|t| t.compatible(&neighbors[1], T) && t.compatible(&neighbors[0], D) && t.compatible(&neighbors[2], R) && t.compatible(&neighbors[3], L));
                if options.len() == 0 {
                    return Err(ErrorMsg::new("No options left"))
                }
                if options.len() != count {
                    for n in 0..4 {
                        let c = neighbors_c[n];
                        if !is_dirty.contains(&c) && let Trace(o) = &neighbors[n] {
                            is_dirty.insert(c);
                            dirty.push(HeapEntry{coords: c, certainty: o.len() as u8});
                        }
                    }
                }
            }
        }

        Ok(())
    }

    fn find_most_expensive_ambiguous(&mut self) -> Option<((isize, isize), Vec<Trace>)> {
            for x in (0..self.tiles[0].len()).rev() {
        for y in (0..self.tiles.len()).rev() {
                if let Trace(options) = &self.tiles[y][x] && options.len() > 1 {
                    return Some(((y as isize, x as isize), options.clone()));
                }
            }
        }
        None
    }

    fn solve_full(mut self) -> Result<Map, ErrorMsg> {
        if let Some((coords, mut choices)) = self.find_most_expensive_ambiguous() {
            choices.sort_by_key(Trace::cost);
            for choice in choices {
                let mut copy = self.clone();
                copy[coords] = Trace(vec![choice]);
                let mut dirty = BinaryHeap::new();
                dirty.push(HeapEntry{coords, certainty: 1});
                let mut is_dirty = HashSet::new();
                is_dirty.insert(coords);
                if !copy.solve_unambiguous(dirty, is_dirty).is_ok() || copy.is_connected(coords) == Some(false) {
                    continue;
                }
                if let Ok(final_map) = copy.solve_full() {
                    return Ok(final_map)
                }
            }

            Err(ErrorMsg::new("No solution found"))
        } else {
            if self.is_connected((0, 0)).unwrap() {
                Ok(self)
            } else {
                Err(ErrorMsg::new("Not connected"))
            }
        }
    }

    fn cost(&self) -> u64 {
        let mut cost = 0;
        let mut y = 0;
        for row in &self.tiles {
            let mut x = 0;
            for t in row {
                if let Trace(options) = t && options.len() == 1 {
                    cost += coord_cost(y, x) * options[0].cost();
                }
                x += 1;
            }
            y += 1;
        }

        cost
    }

    fn is_connected(&self, seed: (isize, isize)) -> Option<bool> {
        let mut to_find = self.tiles.iter().map(|t| t.iter().filter(|tt| **tt != Blocked).count()).sum::<usize>();
        let mut coords = seed;
        let mut dir = match &self[coords] {
            Trace(trace) if trace.len() == 1 => {
                trace[0].clone()
            },
            _ => return None
        }.valid_dir();
        loop {
            to_find -= 1;
            let trace = match &self[coords] {
                Trace(trace) if trace.len() == 1 => {
                    trace[0].clone()
                },
                _ => return None
            };
            dir = match trace {
                TR if dir == D => R,
                TR if dir == L => T,
                DR if dir == T => R,
                DR if dir == L => D,
                TL if dir == D => L,
                TL if dir == R => T,
                DL if dir == T => L,
                DL if dir == R => D,
                H if dir == R => R,
                H if dir == L => L,
                V if dir == T => T,
                V if dir == D => D,
                _ => {
                    println!("{}", self.to_string());
                    unreachable!("Invalid : entered a {:?} from direction {:?} {:?}", trace, dir, coords)
                }
            };
            coords = match dir {
                T => (coords.0 - 1, coords.1),
                D => (coords.0 + 1, coords.1),
                L => (coords.0, coords.1 - 1),
                R => (coords.0, coords.1 + 1)
            };
            if coords == seed {
                break;
            }
        }
        Some(to_find == 0)
    }

}

impl Display for Map {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.tiles.iter().map(|row| row.iter().map(Tile::to_char).collect::<String>()).join("\n").as_str())
    }
}

impl Index<(isize, isize)> for Map {
    type Output = Tile;
    fn index(&self, index: (isize, isize)) -> &Self::Output {
        if index.0 >= 0 && index.1 >= 0 && let Some(row) = self.tiles.get(index.0 as usize) && let Some(tile) = row.get(index.1 as usize) {
            tile
        } else {
            &Blocked
        }
    }
}
impl IndexMut<(isize, isize)> for Map {
    fn index_mut(&mut self, index: (isize, isize)) -> &mut Self::Output {
        if let Some(row) = self.tiles.get_mut(index.0 as usize) && let Some(tile) = row.get_mut(index.1 as usize) {
            tile
        } else {
            panic!("Tile {:?} is oob", index)
        }
    }
}


#[derive(PartialEq, Eq)]
struct HeapEntry { coords: (isize, isize), certainty: u8 }

impl PartialOrd for HeapEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for HeapEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        self.certainty.cmp(&other.certainty).then(self.coords.0.cmp(&other.coords.0)).then(self.coords.1.cmp(&other.coords.1))
    }
}

fn coord_cost(y: usize, x: usize) -> u64 {
    1 + y as u64 + (x * 1000) as u64
}

pub fn run_part_1(actual: bool) -> Result<String, ErrorMsg> {
    let (mut map, dirty, is_dirty) = Map::init(actual)?;

    map.solve_unambiguous(dirty, is_dirty)?;

    println!("{}", map.to_string());
    println!();

    Ok(map.cost().to_string())
}

pub fn run_part_2(actual: bool) -> Result<String, ErrorMsg> {
    let (mut map, dirty, is_dirty) = Map::init(actual)?;

    map.solve_unambiguous(dirty, is_dirty)?;
    map = map.solve_full()?;

    println!("{}", map.to_string());
    println!();

    Ok(map.cost().to_string())
}