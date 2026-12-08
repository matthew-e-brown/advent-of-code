use std::num::ParseIntError;

use aoc_utils::arrayvec::ArrayString;

/// A single instruction that provides [directions][Direction] to a named position.
#[derive(Debug, Clone, Copy)]
pub struct Instruction<'a> {
    pub name: &'a str,
    pub direction: Direction<'a>,
}

/// Directions to a named position.
#[derive(Debug, Clone, Copy)]
pub enum Direction<'a> {
    IsAt { x: isize, y: isize },
    IsFrom { dx: isize, dy: isize, from: &'a str },
    IsBetween { a: &'a str, b: &'a str },
}

/// Errors that may occur when parsing an [`Instruction`] from text.
#[derive(Debug, thiserror::Error)]
pub enum ParseInstructionError {
    #[error("syntax error: {0}")]
    Syntax(#[from] SyntaxError),
    #[error("invalid integer: {0}")]
    BadInt(#[from] ParseIntError),
}

/// Error caused by malformed input [`Instruction`] text.
#[derive(Debug, thiserror::Error)]
#[error("expected {exp}; found \"{acc}\"")]
pub struct SyntaxError {
    exp: &'static str,
    acc: ErrorSnippet,
}

/// A short stack-sized string for error reporting.
///
/// 11 bytes is long enough to hold:
///
/// - 8 bytes plus the 3-byte UTF-8 encoding of U+2026 '…' (`0xE2 0x80 0xA6`).
/// - The text "whitespace" (10 bytes).
/// - The text "end of text" or "end of line" (11 bytes exactly).
type ErrorSnippet = ArrayString<11>;

impl<'a> Instruction<'a> {
    /// Parses an instruction out of a line of text.
    pub fn parse(str: &'a str) -> Result<Instruction<'a>, ParseInstructionError> {
        let mut parser = Parser::new(str);

        let name = parser.parse::<tok::Ident>()?;
        let _ = parser.parse::<tok::Is>()?;

        let direction = if let Some(_) = parser.try_parse::<tok::At>() {
            let x = parser.parse::<tok::Int>()?;
            let _ = parser.parse::<tok::Comma>()?;
            let y = parser.parse::<tok::Int>()?;
            Direction::IsAt {
                x: x.as_str().parse()?,
                y: y.as_str().parse()?,
            }
        } else if let Some(_) = parser.try_parse::<tok::Between>() {
            let a = parser.parse::<tok::Ident>()?;
            let _ = parser.parse::<tok::And>()?;
            let b = parser.parse::<tok::Ident>()?;
            Direction::IsBetween {
                a: a.as_str(),
                b: b.as_str(),
            }
        } else if let Some(dx) = parser.try_parse::<tok::Int>() {
            let _ = parser.parse::<tok::Comma>()?;
            let dy = parser.parse::<tok::Int>()?;
            let _ = parser.parse::<tok::From>()?;
            let from = parser.parse::<tok::Ident>()?;
            Direction::IsFrom {
                dx: dx.as_str().parse()?,
                dy: dy.as_str().parse()?,
                from: from.as_str(),
            }
        } else {
            return Err(ParseInstructionError::Syntax(parser.expected("'at', 'between', or int")));
        };

        let _ = parser.parse::<tok::EndOfText>()?;

        Ok(Instruction { name: name.as_str(), direction })
    }
}

#[derive(Debug, Clone)]
struct Parser<'s> {
    stream: &'s str,
}

impl<'s> Parser<'s> {
    pub fn new(stream: &'s str) -> Self {
        Parser { stream }
    }

    /// Returns a syntax error for the current position in the stream.
    pub fn expected(&self, exp: &'static str) -> SyntaxError {
        SyntaxError { exp, acc: self.error_snippet() }
    }

    /// Reads up to the next whitespace character (clamped at most 8 characters), and returns the text found.
    pub fn error_snippet(&self) -> ErrorSnippet {
        // If we are currently already sitting on whitespace, report that as the error.
        if self.stream.starts_with(char::is_whitespace) {
            ErrorSnippet::from("whitespace").unwrap()
        } else {
            // Otherwise, read until the next instance of whitespace
            let mut fork = self.clone();
            if let Some(token) = fork.advance_while(|c| !c.is_whitespace()) {
                // Take up to 8 bytes from this one.
                let n = token.floor_char_boundary(8);
                let mut buf = ErrorSnippet::from(&token[..n]).unwrap();
                if token.len() > 8 {
                    buf.push('…');
                }
                buf
            } else {
                ErrorSnippet::from("end of text").unwrap()
            }
        }
    }

    /// Advance the stream forwards past the current whitespace.
    pub fn skip_whitespace(&mut self) {
        self.advance_while(char::is_whitespace);
    }

    /// Advance the stream by `n` bytes and return the trimmed section. If there are fewer than `n` bytes remaining,
    /// `None` is returned.
    pub fn advance(&mut self, n: usize) -> Option<&'s str> {
        let (start, rest) = self.stream.split_at_checked(n)?;
        self.stream = rest;
        Some(start)
    }

    /// Advance the stream forward while `f` returns `true`. If no characters match `f`, `None` is returned.
    pub fn advance_while(&mut self, mut f: impl FnMut(char) -> bool) -> Option<&'s str> {
        let mut len = self.stream.len();
        for (i, c) in self.stream.char_indices() {
            if !f(c) {
                len = i;
                break;
            }
        }

        // If we failed on the first char, return none.
        if len == 0 { None } else { Some(self.advance(len).unwrap()) }
    }

    /// Checks if the current stream starts with the given string.
    pub fn starts_with(&mut self, s: &str) -> bool {
        self.stream.starts_with(s)
    }

    /// Returns the next character in the parser (if any) without advancing the stream.
    pub fn peek_char(&self) -> Option<char> {
        self.stream.chars().next()
    }

    /// Attempt to parse the given token out of this parser.
    ///
    /// Whitespace after the token is automatically skipped; whitespace before the token is not. To skip whitespace
    /// before the token, use [`Self::skip_whitespace()`]. To avoid skipping whitespace after the token, call
    /// [`Token::parse`] directly.
    pub fn parse<T: Parse<'s>>(&mut self) -> Result<T, SyntaxError> {
        let token = T::parse(self)?;
        self.skip_whitespace();
        Ok(token)
    }

    /// Attempt to parse the given token out of this parser; if the parse fails, the parser is left unchanged.
    pub fn try_parse<T: Parse<'s>>(&mut self) -> Option<T> {
        let mut fork = self.clone();
        match fork.parse::<T>() {
            Ok(token) => {
                *self = fork;
                Some(token)
            },
            Err(_) => None,
        }
    }
}

/// Things that can be parsed out of a [`Parser`].
trait Parse<'s>: Sized {
    /// Parse this item out of a [`Parser`].
    fn parse(parser: &mut Parser<'s>) -> Result<Self, SyntaxError>;
}

/// Token definitions.
mod tok {
    use super::{Parse, Parser, SyntaxError};

    // Possible forms of the input:
    //
    // 1: ([A-Z]+) is at (-?\d+),(-?\d+)
    // 2: ([A-Z]+) is ([+-]\d+),([+-]\d+) from ([A-Z]+)
    // 3: ([A-Z]+) is between ([A-Z]+) and ([A-Z]+)

    #[rustfmt::skip] #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)] pub struct Ident<'s>(pub &'s str);
    #[rustfmt::skip] #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)] pub struct Int<'s>(pub &'s str);
    #[rustfmt::skip] #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)] pub struct Comma;
    #[rustfmt::skip] #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)] pub struct Is;
    #[rustfmt::skip] #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)] pub struct At;
    #[rustfmt::skip] #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)] pub struct And;
    #[rustfmt::skip] #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)] pub struct From;
    #[rustfmt::skip] #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)] pub struct Between;
    #[rustfmt::skip] #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)] pub struct EndOfText;

    impl<'s> Ident<'s> {
        pub fn as_str(&self) -> &'s str {
            self.0
        }
    }

    impl<'s> Int<'s> {
        pub fn as_str(&self) -> &'s str {
            self.0
        }
    }

    macro_rules! literal {
        ($name:path = $str:literal) => {
            literal!($name = $str as concat!("'", $str, "'"));
        };
        ($name:path = $str:literal as $expected:expr) => {
            impl<'s> Parse<'s> for $name {
                fn parse(parser: &mut Parser<'s>) -> Result<Self, SyntaxError> {
                    if parser.starts_with($str) {
                        parser.advance(($str).len()).unwrap();
                        Ok($name)
                    } else {
                        Err(parser.expected($expected))
                    }
                }
            }
        };
    }

    literal!(Comma = "," as "comma");
    literal!(Is = "is");
    literal!(At = "at");
    literal!(And = "and");
    literal!(From = "from");
    literal!(Between = "between");

    impl<'s> super::Parse<'s> for Ident<'s> {
        fn parse(parser: &mut Parser<'s>) -> Result<Self, SyntaxError> {
            match parser.advance_while(|c| c.is_ascii_uppercase()) {
                Some(str) => Ok(Ident(str)),
                None => Err(parser.expected("identifier")),
            }
        }
    }

    impl<'s> super::Parse<'s> for Int<'s> {
        fn parse(parser: &mut Parser<'s>) -> Result<Self, SyntaxError> {
            // We want to advance past any +/- if present, and then advance past any digits, if present. But we want the
            // final captured span to include the +/-. To do this with the simple Parser API we have, we'll fork the
            // parser, scan for both separately, and then use that to find the total number of bytes to advance. Cloning
            // the parser is super cheap since it just holds a string slice.
            let mut fork = parser.clone();

            let mut length = 0;
            if fork.starts_with("+") || fork.starts_with("-") {
                fork.advance(1);
                length += 1;
            }

            match parser.advance_while(|c| c.is_ascii_digit()) {
                Some(str) => length += str.len(),
                None => return Err(parser.expected("int")),
            }

            // We now already know it's safe to advance this many bytes.
            Ok(Int(parser.advance(length).unwrap()))
        }
    }

    impl<'s> super::Parse<'s> for EndOfText {
        fn parse(parser: &mut Parser<'s>) -> Result<Self, SyntaxError> {
            match parser.peek_char() {
                Some(_) => Err(parser.expected("end of text")),
                None => Ok(EndOfText),
            }
        }
    }
}
