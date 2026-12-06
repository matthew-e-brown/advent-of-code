mod microwave;

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, VecDeque};
use std::fmt::Display;

use aoc_utils::vprintln;

use self::microwave::{Button, Screen};

fn main() {
    let all_buttons: Vec<Button> = aoc_utils::puzzle_input()
        .split_whitespace()
        .map(|s| match s.parse() {
            Ok(button) => button,
            Err(err) => panic!("invalid button in puzzle input: {err}"),
        })
        .collect();

    // We want to figure out all possible numbers that could be created by pressing *any number* of buttons. This
    // includes repeat button presses; so, in theory, a sequence of button presses could be infinitely long. The only
    // thing that prevents a sequence from reaching infinite length is the fact that the screen is capped at 4-digits
    // long. This means that all sequences will eventually reach a point where all possible buttons will either do
    // nothing or result in a value we have already seen before.
    //
    // Since we want to explore arbitrary-length button sequences, rather than using some itertools permutations thing,
    // we'll just use a BFS.

    // I wanna be able to display the output exactly as it appears in the example (for no reason other than it would
    // make me happy), so I'll keep track of the specific set of combinations that gave each display value. It would
    // almost certainly be faster to use a HashMap in this case because we're doing *so* many checks, but... I want them
    // to appear in order!
    let mut seen = BTreeMap::<Screen, Box<[Button]>>::new();
    let mut queue = VecDeque::<(Screen, Vec<Button>)>::new();

    // Start with the empty sequence.
    queue.push_back((Screen::new(), Vec::new()));

    while let Some((screen, mut sequence)) = queue.pop_front() {
        match seen.entry(screen) {
            // If we've already seen this screen before (from a previous iteration), we don't need to bother exploring.
            Entry::Occupied(_) => continue,
            Entry::Vacant(entry) => {
                // We haven't seen this screen yet! Add it to the map, and then queue all follow-up paths.
                entry.insert(sequence.clone().into_boxed_slice());
                for &button in &all_buttons {
                    sequence.push(button);
                    queue.push_back((screen.with_button(button), sequence.clone()));
                    sequence.pop();
                }
            },
        }
    }

    // Now we just need to sum them up. If we were trying to be fast, we would just do this summing during the
    // traversal, but again, I wanted to print these all nice like in the example :P
    let mut sum_all = 0;
    let mut sum_lt3 = 0;
    for (screen, combo) in seen {
        vprintln!(1, "{screen}: {}", ButtonCombo(&combo));

        if combo.len() <= 3 {
            sum_lt3 += screen.as_num() as usize;
        }

        sum_all += screen.as_num() as usize;
    }

    println!("Sum of reachable with <=3 button presses (part 1): {sum_lt3}");
    println!("Sum of reachable with any number of presses (part 2): {sum_all}");
}

/// [`Display`] wrapper for a list of buttons that prints without any `[]` around the outer list.
struct ButtonCombo<'a>(&'a [Button]);

impl<'a> Display for ButtonCombo<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.0.len() == 0 {
            write!(f, "(no buttons pushed)")?;
        } else {
            for button in self.0 {
                write!(f, "{button}")?;
            }
        }
        Ok(())
    }
}
