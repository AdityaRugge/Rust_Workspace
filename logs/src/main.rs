use std::fs;

fn main() {
    match fs::read_to_string("../logs.txt") {
        Ok(contents) => println!("File contents: {}", contents),
        Err(e) => eprintln!("Error reading file: {}", e),
    }
}