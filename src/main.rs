mod options;
mod reader;
mod matcher;
mod output;
mod cli;

use options::SearchOptions;
use cli::Cli;
use clap::Parser;

fn main() {
    let args = Cli::parse();

    let opts = SearchOptions::new(args.ignore_case, args.line_numbers);

    let content = match &args.file {
        Some(filename) => reader::read_file(filename),
        None => reader::read_stdin(),
    };

    let content = match content {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error: {}", e);
            return;
        }
    };

    for (i, line) in content.lines().enumerate() {
        if matcher::is_match(line, &args.pattern, &opts) {
            println!("{}", output::format_line(i + 1, line, &opts));
        }
    }
}
