use std::fs;

fn main() {
    let file = fs::read_to_string("../logs.txt");
    println!("File contents: {:#?}", file);
}