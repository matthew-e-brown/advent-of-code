use std::collections::BTreeMap;
use std::fmt::Display;
use std::num::ParseIntError;

// cspell:words bksp

fn main() {
    let buttons: Vec<Button> = aoc_utils::puzzle_input()
        .split_whitespace()
        .map(|s| match s.try_into() {
            Ok(button) => button,
            Err(err) => panic!("invalid button in puzzle input: {err}"),
        })
        .collect();

    // I wanna be able to display the output exactly as it appears in the example (for no reason other than it would
    // make me happy), so I'll keep track of the specific set of combinations that gave each display value.
    let mut distinct_values = BTreeMap::<usize, ButtonCombo>::new();

    // Start with zero buttons:
    distinct_values.insert(push_buttons(&ButtonCombo::Empty), ButtonCombo::Empty);

    // All combinations of "at most 3" buttons. If this was "at most N" buttons, I'd have to write some funky recursive
    // cartesian-product helper thing, or give in and import itertools. But here I can just use some for loops... Since
    // I want to also include all combinations of length 1 and 2,
    for i in 0..buttons.len() {
        let combo = ButtonCombo::Single([buttons[i]]);
        let value = push_buttons(&combo);
        distinct_values.insert(value, combo);

        for j in 0..buttons.len() {
            let combo = ButtonCombo::Double([buttons[i], buttons[j]]);
            let value = push_buttons(&combo);
            distinct_values.insert(value, combo);

            for k in 0..buttons.len() {
                let combo = ButtonCombo::Triple([buttons[i], buttons[j], buttons[k]]);
                let value = push_buttons(&combo);
                distinct_values.insert(value, combo);
            }
        }
    }

    // Now we just need to sum them up.
    let mut distinct_sum = 0;
    for (value, combo) in distinct_values {
        aoc_utils::vprintln!(1, "{value}: {combo}");
        distinct_sum += value;
    }

    println!("Sum of every number reachable with at least 3 button presses (part 1): {distinct_sum}");
}

fn push_buttons(buttons: &ButtonCombo) -> usize {
    aoc_utils::vprintln!(2, "{buttons}:");

    let mut microwave = Microwave::new();

    for button in buttons.as_slice() {
        microwave.push(button);
    }

    microwave.as_num()
}

/// The current state of the microwave screen.
#[derive(Debug, Clone)]
pub struct Microwave(String);

impl Microwave {
    pub fn new() -> Self {
        Self(String::from("0"))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn as_num(&self) -> usize {
        self.0.parse().expect("microwave screen should always be numeric")
    }

    pub fn push(&mut self, button: &Button) {
        aoc_utils::vprint!(2, "\tApplying {button} to {self}: ");
        match button {
            Button::Append(s) => {
                if self.0 == "0" {
                    self.0.clear();
                }
                self.0.push_str(s)
            },
            Button::Multiply(n) => self.0 = format!("{}", self.as_num() * n),
            Button::Divide(n) => self.0 = format!("{}", self.as_num() / n),
            Button::Replace(a, b) => self.0 = self.0.replace(a, b),
            Button::Octal => self.0 = format!("{:o}", self.as_num()),
            Button::Backspace => {
                self.0.pop();
                if self.0.len() == 0 {
                    self.0.push_str("0");
                }
            },
        }
        aoc_utils::vprintln!(2, "{self}");
    }
}

impl Display for Microwave {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

/// One of the buttons on the _Fancy Microwave._
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button<'a> {
    /// `[A]`
    Append(&'a str),
    /// [`*A`]
    Multiply(usize),
    /// [`/A`]
    Divide(usize),
    /// `[A->B]`
    Replace(&'a str, &'a str),
    /// `[oct]`
    Octal,
    /// `[bksp]`
    Backspace,
}

// I just felt like doing a full proper FromStr impl today instead of parsing in main like the last few days.
// Writing these is kinda cathartic to me.

// (Except we aren't actually using FromStr here since we want to borrow the lifetime of the original string).
impl<'a> TryFrom<&'a str> for Button<'a> {
    type Error = ParseButtonError;

    fn try_from(s: &'a str) -> Result<Self, Self::Error> {
        let s = s.strip_circumfix("[", "]").ok_or(ParseButtonError::MissingBrackets)?;
        match s.as_bytes() {
            b"" => Err(ParseButtonError::Empty),
            b"oct" => Ok(Button::Octal),
            b"bksp" => Ok(Button::Backspace),
            [b'*', ..] => Ok(Button::Multiply(s[1..].parse()?)),
            [b'/', ..] => Ok(Button::Divide(s[1..].parse()?)),
            _ => match s.split_once("->") {
                Some((a, b)) => Ok(Button::Replace(a, b)),
                None => Ok(Button::Append(s)),
            },
        }
    }
}

#[derive(thiserror::Error, Debug)]
pub enum ParseButtonError {
    #[error("missing square brackets")]
    MissingBrackets,
    #[error("invalid integer: {0}")]
    BadInt(#[from] ParseIntError),
    #[error("button is empty")]
    Empty,
}

impl<'a> Display for Button<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Button::Append(s) => write!(f, "[{s}]"),
            Button::Multiply(n) => write!(f, "[*{n}]"),
            Button::Divide(n) => write!(f, "[/{n}]"),
            Button::Replace(a, b) => write!(f, "[{a}->{b}]"),
            Button::Octal => write!(f, "[oct]"),
            Button::Backspace => write!(f, "[bksp]"),
        }
    }
}

#[derive(Debug, Clone)]
enum ButtonCombo<'a> {
    Empty,
    Single([Button<'a>; 1]),
    Double([Button<'a>; 2]),
    Triple([Button<'a>; 3]),
}

impl<'a> ButtonCombo<'a> {
    #[allow(dead_code)]
    pub fn len(&self) -> usize {
        match self {
            ButtonCombo::Empty => 0,
            ButtonCombo::Single(_) => 1,
            ButtonCombo::Double(_) => 2,
            ButtonCombo::Triple(_) => 3,
        }
    }

    pub fn as_slice(&self) -> &[Button<'a>] {
        match self {
            ButtonCombo::Empty => &[],
            ButtonCombo::Single(arr) => &arr[..],
            ButtonCombo::Double(arr) => &arr[..],
            ButtonCombo::Triple(arr) => &arr[..],
        }
    }
}

impl<'a> Display for ButtonCombo<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if matches!(self, ButtonCombo::Empty) {
            write!(f, "(no buttons pushed)")?;
        } else {
            for button in self.as_slice() {
                write!(f, "{button}")?;
            }
        }

        Ok(())
    }
}
