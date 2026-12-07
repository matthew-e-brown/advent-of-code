use std::collections::HashMap;
use std::error::Error;

use aoc_utils::regex::Regex;
use aoc_utils::vprintln;

fn main() {
    let input = parse_input(aoc_utils::puzzle_input()).map(|res| match res {
        Ok(inst) => inst,
        Err(err) => panic!("{err}"),
    });

    let mut map = HashMap::new();
    for Instruction { label, location } in input {
        map.entry(label).or_insert(Vec::new()).push(location);
    }

    // Now we can (hopefully) just recursively resolve instructions, starting with SHOVEL...
    // I'm worried that this'll lead to a stack overflow, and that we may want to cache known paths...
    let (sx, sy) = match search("SHOVEL", &map, 0) {
        Some(pos) => pos,
        None => panic!("failed to find shovel position"),
    };

    println!("Shovel position (part 1): {sx},{sy}");
}

// Ugh... this code is *so* messy. Bleh.

#[derive(Debug, Clone)]
pub struct Instruction<'a> {
    pub label: &'a str,
    pub location: Location<'a>,
}

#[derive(Debug, Clone)]
pub enum Location<'a> {
    At { x: isize, y: isize },
    Rel { dx: isize, dy: isize, from: &'a str },
    Between { a: &'a str, b: &'a str },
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
            let location = Location::At { x, y };
            Ok(Instruction { label, location })
        } else if let Some((_match, [label, dx, dy, from])) = re_rel.captures(line).map(|caps| caps.extract()) {
            let dx = dx.parse().map_err(|e| format!("invalid integer on line {i}: {e}"))?;
            let dy = dy.parse().map_err(|e| format!("invalid integer on line {i}: {e}"))?;
            let location = Location::Rel { dx, dy, from };
            Ok(Instruction { label, location })
        } else if let Some((_match, [label, a, b])) = re_between.captures(line).map(|caps| caps.extract()) {
            let location = Location::Between { a, b };
            Ok(Instruction { label, location })
        } else {
            Err(format!("unknown instruction on line {i}: {line}"))?
        }
    })
}

fn search<'i: 'm, 'm>(goal: &'i str, map: &HashMap<&'i str, Vec<Location>>, indent: usize) -> Option<(isize, isize)> {
    let possible_locations = match map.get(goal) {
        Some(possibles) => possibles,
        None => {
            vprintln!(1, "{goal} is not in the map.");
            return None;
        },
    };

    for location in possible_locations {
        let (x, y) = match location {
            &Location::At { x, y } => {
                vprintln!(1, "{:indent$}{goal} is at {x},{y}", "");
                (x, y)
            },
            &Location::Rel { dx, dy, from } => {
                vprintln!(1, "{:indent$}{goal} is {dx:+},{dy:+} from {from}", "");
                let Some((x, y)) = search(from, map, indent + 4) else { continue };
                (x + dx, y + dy)
            },
            &Location::Between { a, b } => {
                vprintln!(1, "{:indent$}{goal} is between {a} and {b}", "");
                let Some((ax, ay)) = search(a, map, indent + 4) else { continue };
                let Some((bx, by)) = search(b, map, indent + 4) else { continue };
                (isize::midpoint(ax, bx), isize::midpoint(ay, by))
            },
        };

        return Some((x, y));
    }

    None
}
