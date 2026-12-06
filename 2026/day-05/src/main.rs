mod microwave;

use std::collections::BTreeMap;
use std::fmt::Display;

use aoc_utils::vprintln;

use self::microwave::{Button, Screen};

// cspell:words bksp

fn main() {
    let buttons: Vec<Button> = aoc_utils::puzzle_input()
        .split_whitespace()
        .map(|s| match s.parse() {
            Ok(button) => button,
            Err(err) => panic!("invalid button in puzzle input: {err}"),
        })
        .collect();

    // I wanna be able to display the output exactly as it appears in the example (for no reason other than it would
    // make me happy), so I'll keep track of the specific set of combinations that gave each display value.
    let mut distinct_values = BTreeMap::<Screen, Vec<Button>>::new();

    // Start with zero buttons:
    let combo = vec![];
    let value = push_buttons(&combo);
    distinct_values.insert(value, combo);

    // All combinations of "at most 3" buttons. If this was "at most N" buttons, I'd have to write some funky recursive
    // cartesian-product helper thing, or give in and import itertools. But here I can just use some for loops... Since
    // I want to also include all combinations of length 1 and 2,
    for i in 0..buttons.len() {
        let combo = vec![buttons[i]];
        let value = push_buttons(&combo);
        distinct_values.entry(value).or_insert(combo);

        for j in 0..buttons.len() {
            let combo = vec![buttons[i], buttons[j]];
            let value = push_buttons(&combo);
            distinct_values.entry(value).or_insert(combo);

            for k in 0..buttons.len() {
                let combo = vec![buttons[i], buttons[j], buttons[k]];
                let value = push_buttons(&combo);
                distinct_values.entry(value).or_insert(combo);
            }
        }
    }

    // Now we just need to sum them up.
    let mut distinct_sum = 0;
    for (value, combo) in distinct_values {
        vprintln!(1, "{value}: {}", ButtonCombo(&combo));
        distinct_sum += value.as_num();
    }

    println!("Sum of every number reachable with at least 3 button presses (part 1): {distinct_sum}");
}

fn push_buttons(buttons: &[Button]) -> Screen {
    vprintln!(2, "{}", ButtonCombo(buttons));

    let mut screen = Screen::new();

    for button in buttons {
        vprintln!(2, "\tApplying {button} to {screen}");
        match *button {
            Button::Append(x) => screen.append(x),
            Button::Multiply(x) => screen.multiply(x),
            Button::Divide(x) => screen.divide(x),
            Button::Replace(rep) => screen.replace(rep),
            Button::Octal => screen.octal(),
            Button::Backspace => screen.backspace(),
        }
    }

    screen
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
