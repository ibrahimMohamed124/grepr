# grepr

A minimal `grep`-like command-line search tool written in Rust.

`grepr` searches for a text pattern in a file (or standard input) and prints the matching lines, optionally with line numbers and case-insensitive matching.

## Features

- Search a file or pipe input via stdin
- Case-insensitive search (`-i`)
- Line numbers in output (`-n`)
- Simple substring matching
- Built with [clap](https://crates.io/crates/clap) for argument parsing

## Installation

Clone the repository and build with Cargo:

```bash
git clone https://github.com/ibrahimMohamed124/grepr.git
cd grepr
cargo build --release
```

The compiled binary will be at `target/release/grepr` (or `target\release\grepr.exe` on Windows).

## Usage

```bash
grepr <PATTERN> [FILE] [OPTIONS]
```

### Arguments

| Argument  | Description                                              |
|-----------|------------------------------------------------------------|
| `PATTERN` | Text to search for (required)                              |
| `FILE`    | File to search. If omitted, `grepr` reads from stdin        |

### Options

| Flag                    | Description                          |
|--------------------------|---------------------------------------|
| `-i`, `--ignore-case`    | Perform a case-insensitive search     |
| `-n`, `--line-numbers`   | Prefix each matching line with its line number |
| `-h`, `--help`           | Print help information                |

### Examples

Search for `"error"` in a file:

```bash
grepr error test.txt
```

Case-insensitive search:

```bash
grepr error test.txt -i
```

Show line numbers with matches:

```bash
grepr error test.txt -n
```

Read from standard input instead of a file:

```bash
cat test.txt | grepr error
```

On Windows (PowerShell/CMD):

```powershell
type test.txt | grepr error
```

## Project Structure

src/
├── main.rs      # Entry point, wires everything together
├── cli.rs       # Command-line argument definitions (clap)
├── options.rs   # Search options (case sensitivity, line numbers)
├── matcher.rs   # Pattern matching logic
├── output.rs    # Formatting matched lines for printing
└── reader.rs    # File and stdin reading
```

## License

This project is licensed under the MIT License.
