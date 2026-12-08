mod input;
use std::collections::{HashMap, VecDeque};

use self::input::{Direction, Instruction};

fn main() {
    let instructions = aoc_utils::puzzle_input()
        .lines()
        .enumerate()
        .map(|(i, line)| match Instruction::parse(line) {
            Ok(inst) => inst,
            Err(err) => panic!("invalid instruction on line {}: {err}", i + 1),
        });

    let mut map = Map::from_instructions(instructions);

    match map.resolve("SHOVEL") {
        Some((x, y)) => println!("Coordinates of 'SHOVEL' (part 1): {x},{y}"),
        None => eprintln!("failed to find 'SHOVEL' coordinates"),
    };

    match map.resolve("X") {
        Some((x, y)) => println!("Coordinates of 'X' (part 2): {x},{y}"),
        None => eprintln!("failed to find 'X' coordinates"),
    }
}

struct Map<'a> {
    known: HashMap<&'a str, (isize, isize)>,
    hints: HashMap<&'a str, VecDeque<Hint<'a>>>,
}

#[derive(Debug, Clone, Copy)]
enum Hint<'a> {
    RelativeTo { dx: isize, dy: isize, to: &'a str },
    MidpointOf { a: &'a str, b: &'a str },
    AcrossFrom { from: &'a str, mid: &'a str },
}

impl<'a> Map<'a> {
    pub fn from_instructions(instructions: impl IntoIterator<Item = Instruction<'a>>) -> Self {
        let mut known = HashMap::<&str, (isize, isize)>::new();
        let mut hints = HashMap::<&str, VecDeque<Hint>>::new();

        for Instruction { name, direction } in instructions {
            // We don't have a complete enough picture with just the instructions in the input alone. We need to
            // extrapolate a bit more information out of what we're given.
            match direction {
                Direction::IsAt { x, y } => {
                    known.insert(name, (x, y));
                },
                Direction::IsFrom { dx, dy, from } => {
                    // `A is +X,+Y from B` -> also implies `B is -X,-Y from A`
                    let name_to_from = Hint::RelativeTo { dx, dy, to: from };
                    let from_to_name = Hint::RelativeTo { dx: -dx, dy: -dy, to: name };
                    hints.entry(name).or_default().push_back(name_to_from);
                    hints.entry(from).or_default().push_back(from_to_name);
                },
                Direction::IsBetween { a, b } => {
                    hints.entry(name).or_default().push_back(Hint::MidpointOf { a, b });
                    // - `A is between B and C` -> also implies that:
                    //   - We can find `B` by adding the vector `C->A` to `A`;
                    //   - We can find `C` by adding the vector `B->A` to `A`.
                    //   - If any two of these points are known, we can solve for the last one.
                    let across_from_b = Hint::AcrossFrom { from: b, mid: name };
                    let across_from_a = Hint::AcrossFrom { from: a, mid: name };
                    hints.entry(a).or_default().push_back(across_from_b);
                    hints.entry(b).or_default().push_back(across_from_a);
                },
            }
        }

        Self { known, hints }
    }

    /// Recursively solves for the location of the given name. If it is not currently known, `None` is returned.
    pub fn resolve(&mut self, name: &'a str) -> Option<(isize, isize)> {
        if let Some(&pos) = self.known.get(name) {
            return Some(pos);
        }

        // [TODO]
        // - Add verbose printing to see where we're going and why we're hanging. It's very interesting to me that it
        //   doesn't even fail: it actually just runs forever.
        // - Current hunch: might wanna try cycle detection? Keep track of a hashset of nodes we're currently trying to
        //   solve so we can skip their hints?

        // Okay, we don't know where this one is yet. What *do* we know? We'll look at the first hint in our list and
        // attempt to resolve that hint recursively. If we don't get anywhere with that, we try the next one. To avoid a
        // recursive call looping back around and attempting to resolve the same hint as an earlier call, we will fully
        // remove it from the list. If we fail to find anything in the current branch, we simply put the hint back in
        // the back of the queue and return up the callstack; hopefully, a later branch of the recursion will find
        // something we missed.
        //
        // NB: We have to do this loop a bit strangely to avoid holding onto `self` or `self.hints` across recursive
        // calls and loop boundaries.
        let n_hints = self.hints.get(name)?.len();
        let mut idx = 0;
        while idx < n_hints {
            // (tbh, I have no idea if this circular queue thing is even gonna work yet... we're totally winging this.)
            // (atm... it looks like nope. I think I've got an infinite loop here. But no stack overflow, shockingly?)
            let hint = self.hints.get_mut(name)?.pop_front()?;

            let mut resolved = None;
            match hint {
                Hint::RelativeTo { dx, dy, to } => {
                    if let Some((x, y)) = self.resolve(to) {
                        resolved = Some((x + dx, y + dy));
                    }
                },
                Hint::MidpointOf { a, b } => {
                    let a = self.resolve(a);
                    let b = self.resolve(b);
                    if let Some(((ax, ay), (bx, by))) = a.zip(b) {
                        let x = ax.midpoint(bx);
                        let y = ay.midpoint(by);
                        resolved = Some((x, y));
                    }
                },
                Hint::AcrossFrom { from, mid } => {
                    let from = self.resolve(from);
                    let mid = self.resolve(mid);
                    if let Some(((from_x, from_y), (mid_x, mid_y))) = from.zip(mid) {
                        let dx = mid_x - from_x;
                        let dy = mid_y - from_y;
                        resolved = Some((mid_x + dx, mid_y + dy));
                    }
                },
            }

            self.hints.get_mut(name)?.push_back(hint);
            idx += 1;

            if let Some(pos) = resolved {
                // Huzzah, we found something! We can formally save this position and return it.
                self.known.insert(name, pos);
                return Some(pos);
            }
        }

        // Didn't find anything yet...
        None
    }
}
