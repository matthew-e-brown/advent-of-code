use std::fmt::{Debug, Display};
use std::io::Write;
use std::num::ParseIntError;
use std::str::FromStr;

// cspell:words bksp

/// The screen of a Fancy Microwave.
#[derive(Debug, Clone, Copy, Eq, Ord, PartialEq, PartialOrd, Hash)]
pub struct Screen {
    digits: Digits,
}

impl Default for Screen {
    fn default() -> Self {
        Self::new()
    }
}

impl Screen {
    pub fn new() -> Self {
        Self { digits: Digits::zero() }
    }

    #[expect(dead_code)]
    pub fn as_str(&self) -> &str {
        self.digits.as_str()
    }

    pub fn as_num(&self) -> u32 {
        self.digits.to_num()
    }

    pub fn with_button(mut self, button: Button) -> Self {
        self.apply_button(button);
        self
    }

    pub fn apply_button(&mut self, button: Button) {
        match button {
            Button::Append(x) => self.append(x),
            Button::Multiply(x) => self.multiply(x),
            Button::Divide(x) => self.divide(x),
            Button::Replace(rep) => self.replace(rep),
            Button::Octal => self.octal(),
            Button::Backspace => self.backspace(),
        }
    }

    /// Appends the digits of another number onto the right-hand side of this one.
    pub fn append(&mut self, other: u32) {
        // If the other number is larger than 9999, this will truncate it to its bottom 4 digits.
        // That'll then shift all 4 of the current digits out as we expect.
        let other = Digits::from_num(other);

        // Convert to u32, shift all of these digits left out of the way, then OR the new digits in.
        // Since we shifted by other.len(), no non-zero digits will overlap.
        let shifted = self.digits.shl(other.len() as u32);
        let merged = shifted.to_be_u32() | other.to_be_u32();
        let bytes = u32::to_be_bytes(merged);
        self.digits = Digits(bytes);
    }

    /// Multiply the number on this display by another.
    pub fn multiply(&mut self, rhs: u32) {
        let prod = self.digits.to_num() * rhs;
        match Digits::try_from_num(prod) {
            Some(result) => self.digits = result,
            None => {},
        }
    }

    /// Divide the number on this display by another.
    pub fn divide(&mut self, rhs: u32) {
        let quot = self.digits.to_num() / rhs;
        match Digits::try_from_num(quot) {
            Some(result) => self.digits = result,
            None => unreachable!("division can only make numbers smaller"),
        };
    }

    /// Replaces occurrences of digits according to `rep`.
    pub fn replace(&mut self, rep: Replace) {
        self.digits = self.digits.replace(rep);
    }

    /// Replaces the digits of this display with their octal representation.
    pub fn octal(&mut self) {
        let num = self.digits.to_num();

        // Using a &mut [u8] for our write call lets us track how many bytes were written. We use a buffer larger than
        // four digits wide so we can detect an overflow more easily.
        let mut buffer = [0u8; 8];
        let total_size = buffer.len();
        let mut cursor = &mut buffer[..];
        write!(cursor, "{num:o}").expect("formatting num to octal should not fail");

        let written = total_size - cursor.len();
        if written <= 4 {
            // Only if we wrote 4 or fewer bytes do we actually copy the result into our screen.
            // We just need to be careful to copy into the right place in our buffer.

            // If we wrote 4 bytes, we want to copy into 0..4.
            // If we wrote 3 bytes, we want to copy into 1..4.
            // If we wrote 2 bytes, we want to copy into 2..4.
            // If we wrote 1 byte, we want to copy into 3..4.
            let dst = &mut self.digits.0[4 - written..];
            dst.copy_from_slice(&buffer[..written]);
        }
    }

    /// Removes the rightmost digit from this display.
    pub fn backspace(&mut self) {
        self.digits = self.digits.shr(1);
    }
}

impl Display for Screen {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.digits.as_str())
    }
}

/// The buttons on a Fancy Microwave.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(Replace),
    Octal,
    Backspace,
}

/// The contents of a replacement `[A->B]` button.
#[derive(Clone, Copy, Eq, PartialEq, Hash)]
pub struct Replace {
    a: u8,
    b: u8,
}

// I just felt like doing a full proper FromStr impl today instead of parsing in main like the last few days.
// Writing these is kinda cathartic to me. They're fun! :3

#[derive(Debug, thiserror::Error)]
pub enum ParseButtonError {
    #[error("invalid button: button has no label")]
    Empty,
    #[error("invalid button: expected square brackets")]
    MissingBrackets,
    #[error("invalid [A] button: {0}")]
    BadAppend(ParseIntError),
    #[error("invalid [*A] button: {0}")]
    BadMultiply(ParseIntError),
    #[error("invalid [/A] button: {0}")]
    BadDivide(ParseIntError),
    #[error("invalid [A->B] button: {0}")]
    BadReplace(#[from] ParseReplaceError),
}

#[derive(Debug, thiserror::Error)]
pub enum ParseReplaceError {
    #[error("A is invalid: {0}")]
    BadIntA(ParseIntError),
    #[error("B is invalid: {0}")]
    BadIntB(ParseIntError),
    #[error("cannot replace more than one digit")]
    TooLarge,
}

impl FromStr for Button {
    type Err = ParseButtonError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let label = s.strip_circumfix("[", "]").ok_or(ParseButtonError::MissingBrackets)?;
        match label.as_bytes() {
            b"" => Err(ParseButtonError::Empty),
            b"oct" => Ok(Button::Octal),
            b"bksp" => Ok(Button::Backspace),
            [b'*', ..] => label[1..].parse().map(Button::Multiply).map_err(ParseButtonError::BadMultiply),
            [b'/', ..] => label[1..].parse().map(Button::Divide).map_err(ParseButtonError::BadDivide),
            _ => match label.split_once("->") {
                Some((a, b)) => {
                    let a = a.parse().map_err(ParseReplaceError::BadIntA)?;
                    let b = b.parse().map_err(ParseReplaceError::BadIntB)?;
                    Ok(Button::Replace(Replace::new(a, b).ok_or(ParseReplaceError::TooLarge)?))
                },
                None => label.parse().map(Button::Append).map_err(ParseButtonError::BadAppend),
            },
        }
    }
}

impl Display for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Button::Append(x) => write!(f, "[{x}]"),
            Button::Multiply(x) => write!(f, "[*{x}]"),
            Button::Divide(x) => write!(f, "[/{x}]"),
            Button::Replace(Replace { a, b }) => write!(f, "[{}->{}]", a as char, b as char),
            Button::Octal => write!(f, "[oct]"),
            Button::Backspace => write!(f, "[bksp]"),
        }
    }
}

#[allow(dead_code)]
impl Replace {
    pub fn new(a: usize, b: usize) -> Option<Self> {
        if a <= 9 && b <= 9 {
            let a = a as u8 + b'0';
            let b = b as u8 + b'0';
            Some(Replace { a, b })
        } else {
            None
        }
    }

    pub fn a_ascii(&self) -> u8 {
        self.a
    }

    pub fn b_ascii(&self) -> u8 {
        self.b
    }

    pub fn a_num(&self) -> u8 {
        self.a - b'0'
    }

    pub fn b_num(&self) -> u8 {
        self.b - b'0'
    }
}

impl Debug for Replace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Replace")
            .field("a", &(self.a as char))
            .field("b", &(self.b as char))
            .finish()
    }
}

/// A sequence of at most four ASCII digits.
///
/// This is the internal value-type used to implement the actions on the Fancy Microwave's [`Screen`].
///
/// Digits are stored as ASCII (0x30-0x39) instead of as raw numbers (0x00-0x09) so that we can borrow a UTF-8 string
/// out of them without needing a temporary buffer.
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd, Hash)]
struct Digits([u8; 4]);

impl Default for Digits {
    fn default() -> Self {
        Self::zero()
    }
}

impl Digits {
    pub fn zero() -> Digits {
        Digits(*b"0000")
    }

    /// Returns the number of digits present. Note that `0` counts as length 1.
    pub fn len(&self) -> usize {
        match self.0 {
            [b'0', b'0', b'0', _] => 1,
            [b'0', b'0', _, _] => 2,
            [b'0', _, _, _] => 3,
            [_, _, _, _] => 4,
        }
    }

    pub fn as_str(&self) -> &str {
        let len = self.len();
        let buf = str::from_utf8(&self.0).expect("ascii digits should always be valid utf8");
        &buf[4 - len..]
    }

    pub fn to_num(self) -> u32 {
        (self.0[0] - b'0') as u32 * 1000
            + (self.0[1] - b'0') as u32 * 100
            + (self.0[2] - b'0') as u32 * 10
            + (self.0[3] - b'0') as u32 * 1
    }

    fn to_be_u32(self) -> u32 {
        u32::from_be_bytes(self.0)
    }

    /// Shifts these digits to the left by `n` places.
    pub fn shl(self, n: u32) -> Self {
        const SHIFT_IN: u32 = u32::from_be_bytes([0, 0, 0, b'0']);

        let mut int = self.to_be_u32();
        for _ in 0..n.min(4) {
            int <<= 8; // Move left by one place
            int |= SHIFT_IN; // Stick the '0' back in the end.
        }

        Digits(u32::to_be_bytes(int))
    }

    /// Shifts these digits to the right by `n` places.
    pub fn shr(self, n: u32) -> Self {
        const SHIFT_IN: u32 = u32::from_be_bytes([b'0', 0, 0, 0]);

        let mut int = self.to_be_u32();
        for _ in 0..n.min(4) {
            int >>= 8;
            int |= SHIFT_IN;
        }

        Digits(u32::to_be_bytes(int))
    }

    pub fn try_from_num(num: u32) -> Option<Self> {
        if num <= 9999 { Some(Digits::from_num(num)) } else { None }
    }

    /// Creates a new [`Digits`] out of the lowest 4 digits of a number.
    pub fn from_num(num: u32) -> Self {
        Digits([
            ((num / 1000) % 10) as u8 + b'0',
            ((num / 100) % 10) as u8 + b'0',
            ((num / 10) % 10) as u8 + b'0',
            ((num / 1) % 10) as u8 + b'0',
        ])
    }

    pub fn replace(self, rep: Replace) -> Self {
        // Only want to replace digits in the region that actually contains non-zeroes.
        let mut buf = self.0.clone();
        for i in (4 - self.len())..4 {
            if buf[i] == rep.a {
                buf[i] = rep.b;
            }
        }
        Digits(buf)
    }
}

impl Display for Digits {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl Debug for Digits {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Digits").field(&self.as_str()).finish()
    }
}
