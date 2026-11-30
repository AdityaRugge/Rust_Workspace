use std::fs;

// // This function takes three parameters: a String, a reference to a String, and a string slice (&str).
// /* The difference between a String and a &str is that 
// a String is an owned, mutable string, 
// while a &str is an immutable string slice. */

// fn string_test(a: String, b: &String, c: &str) { 
//     println!("a: {}", a);
//     println!("b: {}", b);  
//     println!("c: {}", c);
// }

// This function takes a string slice as input and returns a vector of strings containing all lines that start with "error".
fn extract_errors(text: &str) -> Vec<String> {
    let split_text: Vec<&str> = text.split('\n').collect();
    let mut errors: Vec<String> = Vec::new();

    for line in split_text {
        if line.starts_with("error") {
            errors.push(line.to_string());
        }
    }
    errors
}

fn main() {
    match fs::read_to_string("../logs.txt") {
        Ok(contents) => {
            let errors = extract_errors(&contents.as_str());
            for error in errors {
                println!("{:#?}", error);
            }
        }
        Err(e) => {
            eprintln!("Error reading file: {}", e);
        }
    }
    // string_test(
    // "red".to_string(),  // Convert &str to String
    // &String::from("green"), // Create a String and pass a reference to it
    // "blue"   // Pass a string slice directly
    // );
}