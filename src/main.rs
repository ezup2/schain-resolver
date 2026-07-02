//! Command line front end for the chain resolver.

use std::path::PathBuf;
use std::process::ExitCode;

use schain::report;
use schain::resolve::{resolve_chain, DEFAULT_MAX_DEPTH};

const USAGE: &str = "usage: schain [--max-depth N] [--json] [--quiet] PATH...";

struct Options {
    json: bool,
    quiet: bool,
    help: bool,
    max_depth: usize,
    paths: Vec<PathBuf>,
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let options = match parse_args(&argv) {
        Ok(options) => options,
        Err(message) => {
            eprintln!("schain: {message}");
            eprintln!("{USAGE}");
            return ExitCode::from(64);
        }
    };

    if options.help {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    if options.paths.is_empty() {
        eprintln!("{USAGE}");
        return ExitCode::from(64);
    }

    let mut worst = 0i32;
    for path in &options.paths {
        match resolve_chain(path, options.max_depth) {
            Ok(chain) => {
                if !options.quiet {
                    if options.json {
                        println!("{}", report::chain_json(&chain));
                    } else {
                        print!("{}", report::chain_text(&chain));
                    }
                }
            }
            Err(err) => {
                let code = err.exit_code();
                if code > worst {
                    worst = code;
                }
                if options.json {
                    eprintln!("{}", report::error_json(&err));
                } else {
                    eprintln!("{}", report::error_text(&err));
                }
            }
        }
    }
    ExitCode::from(worst as u8)
}

fn parse_args(argv: &[String]) -> Result<Options, String> {
    let mut options = Options {
        json: false,
        quiet: false,
        help: false,
        max_depth: DEFAULT_MAX_DEPTH,
        paths: Vec::new(),
    };
    let mut iter = argv.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--json" => options.json = true,
            "--quiet" | "-q" => options.quiet = true,
            "--help" | "-h" => options.help = true,
            "--max-depth" => {
                let value = iter
                    .next()
                    .ok_or_else(|| "--max-depth needs a value".to_string())?;
                options.max_depth = parse_depth(value)?;
            }
            other if other.starts_with("--max-depth=") => {
                options.max_depth = parse_depth(&other["--max-depth=".len()..])?;
            }
            other if other.starts_with('-') && other != "-" => {
                return Err(format!("unknown flag {other}"));
            }
            other => options.paths.push(PathBuf::from(other)),
        }
    }
    Ok(options)
}

fn parse_depth(value: &str) -> Result<usize, String> {
    match value.parse::<usize>() {
        Ok(0) => Err("--max-depth must be at least 1".to_string()),
        Ok(depth) => Ok(depth),
        Err(_) => Err(format!("--max-depth expects a number, got {value}")),
    }
}
