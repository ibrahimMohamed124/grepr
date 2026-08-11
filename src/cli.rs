// src/cli.rs
use clap::Parser;

#[derive(Parser)]
#[command(name = "grepr")]
pub struct Cli {
    pub pattern: String,

    /// File to search. If omitted, grepr reads from stdin instead.
    pub file: Option<String>,

    #[arg(short = 'i', long = "ignore-case")]
    pub ignore_case: bool,

    #[arg(short = 'n', long = "line-numbers")]
    pub line_numbers: bool,
}
