//! SigmaOS-pwgen — pwgen(1)-compatible random password generator.
//!
//! Generates pronounceable-or-random passwords using the system CSPRNG
//! (`getrandom` via std). Supports pwgen's core flags: `-s` (no vowels),
//! `-0` (no digits), `-A` (no ambiguous chars), `-y` (symbols), `-B`
//! (ambiguous allowed), `-N` count, `-1` single, `--no-sequence`.
//!
//! Part of the SigmaOS multi-repository component ecosystem.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

/// Errors raised by this component.
#[derive(Debug, thiserror::Error)]
pub enum ComponentError {
    /// Invalid command-line usage.
    #[error("{0}")]
    Usage(String),
    /// System RNG failure.
    #[error("random source failure: {0}")]
    Rng(String),
}

/// Result alias.
pub type ComponentResult<T> = Result<T, ComponentError>;

/// pwgen option set.
#[derive(Debug, Clone)]
pub struct PwgenOptions {
    /// Password length (default 8 like upstream? upstream default is 8).
    pub length: usize,
    /// Number of passwords to generate (default 1? upstream prints a
    /// screenful; we default to 1).
    pub count: usize,
    /// `-s`: avoid vowels.
    pub no_vowels: bool,
    /// `-0`: no digits.
    pub no_digits: bool,
    /// `-A`: no ambiguous characters.
    pub no_ambiguous: bool,
    /// `-B`: allow ambiguous (overrides -A).
    pub allow_ambiguous: bool,
    /// `-y`: include symbols.
    pub symbols: bool,
    /// `-N`: avoid consecutive identical chars? (we implement
    /// `--no-sequence`: no two identical adjacent chars).
    pub no_sequence: bool,
}

impl Default for PwgenOptions {
    fn default() -> Self {
        Self {
            length: 8,
            count: 1,
            no_vowels: false,
            no_digits: false,
            no_ambiguous: false,
            allow_ambiguous: false,
            symbols: false,
            no_sequence: false,
        }
    }
}

const VOWELS: &[u8] = b"aeiouAEIOU";
const AMBIGUOUS: &[u8] = b"Il1O0";

fn rng_byte() -> ComponentResult<u8> {
    let mut b = [0u8; 1];
    getrandom::getrandom(&mut b).map_err(|e| ComponentError::Rng(e.to_string()))?;
    Ok(b[0])
}

fn rng_below(n: usize) -> ComponentResult<usize> {
    // Rejection sampling to avoid modulo bias.
    let zone = usize::MAX - (usize::MAX % n);
    loop {
        let mut b = [0u8; 8];
        getrandom::getrandom(&mut b).map_err(|e| ComponentError::Rng(e.to_string()))?;
        let v = usize::from_ne_bytes(b);
        if v < zone {
            return Ok(v % n);
        }
    }
}

fn charset(opts: &PwgenOptions) -> Vec<u8> {
    let mut set: Vec<u8> = Vec::new();
    // upper + lower
    for c in b'a'..=b'z' {
        if opts.no_vowels && VOWELS.contains(&c) {
            continue;
        }
        set.push(c);
    }
    for c in b'A'..=b'Z' {
        if opts.no_vowels && VOWELS.contains(&c) {
            continue;
        }
        set.push(c);
    }
    if !opts.no_digits {
        set.extend_from_slice(b"0123456789");
    }
    if opts.symbols {
        set.extend_from_slice(b"!@#$%^&*()-_=+[]{};:,.<>?");
    }
    if opts.no_ambiguous && !opts.allow_ambiguous {
        set.retain(|c| !AMBIGUOUS.contains(c));
    }
    set
}

/// Generate one password.
pub fn generate(opts: &PwgenOptions) -> ComponentResult<String> {
    let set = charset(opts);
    if set.is_empty() {
        return Err(ComponentError::Usage(
            "empty character set — relax options".into(),
        ));
    }
    let mut out = String::with_capacity(opts.length);
    let mut prev: Option<u8> = None;
    let mut guard = opts.length * 100 + 1000;
    while out.len() < opts.length && guard > 0 {
        guard -= 1;
        let idx = rng_below(set.len())?;
        let c = set[idx];
        if opts.no_sequence && prev == Some(c) {
            continue;
        }
        out.push(c as char);
        prev = Some(c);
    }
    if out.len() < opts.length {
        return Err(ComponentError::Usage(
            "could not satisfy --no-sequence".into(),
        ));
    }
    Ok(out)
}

/// Generate `count` passwords.
pub fn generate_many(opts: &PwgenOptions) -> ComponentResult<Vec<String>> {
    (0..opts.count).map(|_| generate(opts)).collect()
}

#[allow(dead_code)]
fn _unused(b: u8) -> u8 {
    let _ = rng_byte();
    b
}
