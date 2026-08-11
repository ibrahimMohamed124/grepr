use std::fs;
use std::io::{self, Read};

pub fn read_file(filename: &str) -> io::Result<String> {
    fs::read_to_string(filename)
}

pub fn read_stdin() -> io::Result<String> {
    let mut buffer = String::new();
    io::stdin().read_to_string(&mut buffer)?;
    Ok(buffer)
}
