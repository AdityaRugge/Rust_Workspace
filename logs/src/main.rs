use std::fs;

fn main() {
    let file = fs::read_to_string("logs.txt").expect("Failed to read file");
    println!("File contents: {}", file);
}
