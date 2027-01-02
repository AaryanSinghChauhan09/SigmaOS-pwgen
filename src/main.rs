#![forbid(unsafe_code)]

//! sigmaos-pwgen — pwgen(1)-compatible CLI.

use sigmaos_pwgen_lib::{generate_many, ComponentError, PwgenOptions};
use std::env;
use std::process::ExitCode;

const USAGE: &str = "pwgen [OPTIONS] [LENGTH]
Generate random passwords.

Options:
  -s            no vowels
  -0            no digits
  -A            no ambiguous characters
  -B            allow ambiguous characters (overrides -A)
  -y            include symbols
  -N COUNT      number of passwords (default 1)
  -1            generate a single password
      --no-sequence  no two identical adjacent characters
  -h, --help    show this help
  -V, --version show version
";

fn parse(args: &[String]) -> Result<PwgenOptions, ComponentError> {
    let mut opts = PwgenOptions::default();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                print!("{USAGE}");
                std::process::exit(0);
            }
            "-V" | "--version" => {
                println!("pwgen 0.1.0 (SigmaOS)");
                std::process::exit(0);
            }
            "-s" => opts.no_vowels = true,
            "-0" => opts.no_digits = true,
            "-A" => opts.no_ambiguous = true,
            "-B" => opts.allow_ambiguous = true,
            "-y" => opts.symbols = true,
            "--no-sequence" => opts.no_sequence = true,
            "-1" => opts.count = 1,
            "-N" => {
                i += 1;
                opts.count = args
                    .get(i)
                    .and_then(|v| v.parse().ok())
                    .ok_or_else(|| ComponentError::Usage("-N needs a count".into()))?;
            }
            a if a.starts_with('-') => {
                return Err(ComponentError::Usage(format!("unknown option: {a}")));
            }
            a => {
                opts.length = a
                    .parse()
                    .map_err(|_| ComponentError::Usage(format!("bad length: {a}")))?;
            }
        }
        i += 1;
    }
    if opts.length == 0 {
        return Err(ComponentError::Usage("length must be positive".into()));
    }
    Ok(opts)
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match parse(&args).and_then(|o| generate_many(&o)) {
        Ok(pws) => {
            for pw in pws {
                println!("{pw}");
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("pwgen: error: {e}");
            ExitCode::from(1)
        }
    }
}
