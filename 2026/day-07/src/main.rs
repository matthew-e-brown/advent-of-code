mod input;
use std::collections::HashMap;

use self::input::{Direction, Instruction};

fn main() {
    let instructions = aoc_utils::puzzle_input()
        .lines()
        .enumerate()
        .map(|(i, line)| match Instruction::parse(line) {
            Ok(inst) => inst,
            Err(err) => panic!("invalid instruction on line {}: {err}", i + 1),
        });

    let mut map = Map::new();
    for Instruction { name, direction: desc } in instructions {
        // We don't have a complete enough picture with just the instructions in the input alone. We need to extrapolate
        // a bit more information out of what we're given:
        //
        // - `A is +X,+Y from B` -> also implies `B is -X,-Y from A`
        // - `A is between B and C` -> also implies that:
        //   - We can find `B` by adding the vector `C->A` to `A`;
        //   - We can find `C` by adding the vector `B->A` to `A`.
        //   - If any two of these points are known, we can solve for the last one.
        //
        // [TODO] Do I combine all the instructions into one knowledge-base as I build out my map? Or do I wait and do
        // it while searching for the shovel?
    }

    // println!("Shovel position (part 1): {sx},{sy}");
}

pub struct Map<'a> {
    positions_by_name: HashMap<&'a str, Position<'a>>,
    names_by_position: HashMap<(isize, isize), Vec<&'a str>>, // Maybe?
}

#[derive(Debug, Clone)]
enum Position<'a> {
    Known((isize, isize)),
    Unknown(Vec<UnknownPos<'a>>),
}

#[derive(Debug, Clone, Copy)]
enum UnknownPos<'a> {
    Relative { dx: isize, dy: isize, from: &'a str },
    Midpoint { a: &'a str, b: &'a str },
}

impl<'a> Map<'a> {
    pub fn new() -> Self {
        Self {
            positions_by_name: HashMap::new(),
            names_by_position: HashMap::new(),
        }
    }

    pub fn add_instruction(&mut self, instruction: Instruction) {
        todo!()
    }

    pub fn find(&mut self, name: &str) -> Option<(isize, isize)> {
        todo!()
    }
}


/*

#[derive(Debug, Clone)]
pub struct Instruction<'a> {
    pub label: &'a str,
    pub location: Location<'a>,
}

#[derive(Debug, Clone)]
pub enum Location<'a> {
    Known { x: isize, y: isize },
    Relative { dx: isize, dy: isize, from: &'a str },
    Midpoint { a: &'a str, b: &'a str },
}

fn parse_input<'a>(input: &'a str) -> impl Iterator<Item = Result<Instruction<'a>, Box<dyn Error>>> + 'a {
    let re_at = Regex::new(r"^([A-Z]+) is at (-?\d+),(-?\d+)$").unwrap();
    let re_rel = Regex::new(r"^([A-Z]+) is ([-+]\d+),([-+]\d+) from ([A-Z]+)$").unwrap();
    let re_between = Regex::new(r"^([A-Z]+) is between ([A-Z]+) and ([A-Z]+)$").unwrap();
    input.lines().enumerate().map(move |(i, line)| -> Result<Instruction<'_>, _> {
        let i = i + 1;
        // Attempt each of the three regexes one after another:
        if let Some((_match, [label, x, y])) = re_at.captures(line).map(|caps| caps.extract()) {
            let x = x.parse().map_err(|e| format!("invalid integer on line {i}: {e}"))?;
            let y = y.parse().map_err(|e| format!("invalid integer on line {i}: {e}"))?;
            let location = Location::Known { x, y };
            Ok(Instruction { label, location })
        } else if let Some((_match, [label, dx, dy, from])) = re_rel.captures(line).map(|caps| caps.extract()) {
            let dx = dx.parse().map_err(|e| format!("invalid integer on line {i}: {e}"))?;
            let dy = dy.parse().map_err(|e| format!("invalid integer on line {i}: {e}"))?;
            let location = Location::Relative { dx, dy, from };
            Ok(Instruction { label, location })
        } else if let Some((_match, [label, a, b])) = re_between.captures(line).map(|caps| caps.extract()) {
            let location = Location::Midpoint { a, b };
            Ok(Instruction { label, location })
        } else {
            Err(format!("unknown instruction on line {i}: {line}"))?
        }
    })
}

fn search<'a>(goal: &'a str, map: &HashMap<&'a str, Vec<Location>>, indent: usize) -> Option<(isize, isize)> {
    let possible_locations = match map.get(goal) {
        Some(possibles) => possibles,
        None => {
            vprintln!(1, "{goal} is not in the map.");
            return None;
        },
    };

    for location in possible_locations {
        let (x, y) = match location {
            &Location::Known { x, y } => {
                vprintln!(1, "{:indent$}{goal} is at {x},{y}", "");
                (x, y)
            },
            &Location::Relative { dx, dy, from } => {
                vprintln!(1, "{:indent$}{goal} is {dx:+},{dy:+} from {from}", "");
                let Some((x, y)) = search(from, map, indent + 4) else {
                    continue;
                };
                (x + dx, y + dy)
            },
            &Location::Midpoint { a, b } => {
                vprintln!(1, "{:indent$}{goal} is between {a} and {b}", "");
                let Some((ax, ay)) = search(a, map, indent + 4) else {
                    continue;
                };
                let Some((bx, by)) = search(b, map, indent + 4) else {
                    continue;
                };
                (isize::midpoint(ax, bx), isize::midpoint(ay, by))
            },
        };

        return Some((x, y));
    }

    None
}
*/
