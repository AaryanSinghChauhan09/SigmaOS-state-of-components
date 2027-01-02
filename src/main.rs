#![forbid(unsafe_code)]

//! sigmaos-state-of-components — fleet health report CLI.
//!
//!   sigmaos-state-of-components report --registry PATH
//!       [--published FILE] [--json]
//!
//! `--published` is a newline-separated list of GitHub repo names
//! (comments with `#` allowed). Without it, publish/drift analysis is
//! skipped and only registry-internal stats are reported.

use sigmaos_state_of_components_lib::model::{load_published, load_registry};
use sigmaos_state_of_components_lib::report::{build, render_json, render_text};
use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "\
sigmaos-state-of-components — fleet health & parity-gap dashboard

USAGE:
    sigmaos-state-of-components report --registry PATH
        [--published FILE] [--json]

EXAMPLE:
    sigmaos-state-of-components report \\
        --registry ~/sigmaos-work/SigmaOS-meta/COMPONENTS.toml \\
        --published /tmp/published.txt";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("report") => run_report(&args[1..]),
        Some("-h") | Some("--help") | Some("help") | None => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Some(other) => {
            eprintln!("unknown subcommand: {other}\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn opt(args: &[String], key: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == key).map(|w| w[1].clone())
}

fn run_report(args: &[String]) -> ExitCode {
    let registry = match opt(args, "--registry") {
        Some(r) => PathBuf::from(r),
        None => {
            eprintln!("error: --registry is required\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    let json = args.iter().any(|a| a == "--json");
    let reg = match load_registry(&registry) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(2);
        }
    };
    let published = match opt(args, "--published") {
        Some(p) => match load_published(&PathBuf::from(&p)) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("error: {e}");
                return ExitCode::from(2);
            }
        },
        None => Vec::new(),
    };
    let report = build(&reg, &published);
    if json {
        println!("{}", render_json(&report));
    } else {
        print!("{}", render_text(&report, &registry.display().to_string()));
    }
    ExitCode::SUCCESS
}
