use std::str::FromStr;

use aoc_utils::vprintln;


fn main() {
    let Params { seed, pwd_start, pwd_length } = match Params::from_str(aoc_utils::puzzle_input()) {
        Ok(params) => params,
        Err(err) => panic!("invalid puzzle input: {err}"),
    };

    let pwd_start = pwd_start - 1; // File is 1-indexed.

    let mut n = 0;
    let mut tmp_buf = Vec::new();
    let mut pass_buf = seed.to_owned().into_bytes(); // Seed is validated to be all-ASCII
    while pass_buf.len() < pwd_start + pwd_length {
        // Get `n` characters, starting at the `n`th character, and append them to the string backwards.
        pass_buf[n..n + n + 1].clone_into(&mut tmp_buf);
        vprintln!(2, "Step {}: {}", n + 1, str::from_utf8(&pass_buf).unwrap());
        tmp_buf.reverse();
        pass_buf.extend_from_slice(&tmp_buf[..]);

        n += 1;
    }

    let pass_buf = str::from_utf8(&pass_buf).expect("seed was verified to be all-ASCII");

    vprintln!(1, "Password found after {n} steps; buffer size is {}", pass_buf.len());
    vprintln!(3, "Full password buffer:\n{pass_buf}\n");

    let password = &pass_buf[pwd_start..pwd_start + pwd_length];

    println!("Pass password word to pass to the pass facility warden (part 1): {password}");
}


#[derive(Debug, Clone)]
pub struct Params {
    pub seed: String,
    pub pwd_start: usize,
    pub pwd_length: usize,
}

#[derive(Debug, thiserror::Error)]
pub enum ParseParamsError {
    #[error("malformed line: expected ':' separator")]
    NoSeparator,
    #[error("invalid seed: {0}")]
    BadSeed(&'static str),
    #[error("invalid password start: {0}")]
    BadStart(&'static str),
    #[error("invalid password length: {0}")]
    BadLength(&'static str),
    #[error("missing field {0}")]
    MissingField(&'static str),
    #[error("unknown field {0}")]
    UnknownField(String),
}

impl FromStr for Params {
    type Err = ParseParamsError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use self::ParseParamsError as E;

        let mut seed = None;
        let mut pwd_start = None;
        let mut pwd_length = None;

        // I suppose it's fine if these are provided in any order.
        for line in s.lines() {
            let (key, val) = line.split_once(":").ok_or(E::NoSeparator)?;
            let val = val.trim_start();
            match key {
                "Seed" if seed.is_none() => seed = Some(val),
                "Password start" if pwd_start.is_none() => pwd_start = Some(val),
                "Password length" if pwd_length.is_none() => pwd_length = Some(val),
                "Seed" | "Password start" | "Password length" => {},
                other => return Err(E::UnknownField(other.to_string())),
            }
        }

        let seed = seed.ok_or(E::MissingField("Seed"))?.to_owned();
        let pwd_start = pwd_start.ok_or(E::MissingField("Password start"))?;
        let pwd_length = pwd_length.ok_or(E::MissingField("Password length"))?;

        if seed.len() < 1 {
            return Err(E::BadSeed("must be at least length 1"));
        } else if !seed.is_ascii() {
            return Err(E::BadSeed("string must be all-ASCII"));
        }

        let pwd_start = pwd_start.parse().map_err(|_| E::BadStart("not an integer"))?;
        let pwd_length = pwd_length.parse().map_err(|_| E::BadLength("not an integer"))?;

        if pwd_start < 1 {
            return Err(E::BadStart("Password start must be at least 1"));
        }

        Ok(Params { seed, pwd_start, pwd_length })
    }
}
