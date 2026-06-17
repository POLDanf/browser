use std::fs::File;
use std::io::{self, Read};

pub fn read_file(file_path: &str) -> io::Result<String> {
    let file = File::open(file_path)?;
    let mut contents = String::new();
    io::BufReader::new(file).read_to_string(&mut contents)?;
    Ok(contents)
}