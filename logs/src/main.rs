use std::fs;

// This function takes three parameters: a String, a reference to a String, and a string slice (&str).
/* The difference between a String and a &str is that 
a String is an owned, mutable string, 
while a &str is an immutable string slice. */

fn string_test(a: String, b: &String, c: &str) { 
    println!("a: {}", a);
    println!("b: {}", b);  
    println!("c: {}", c);
}

fn main() {
    string_test(
    "red".to_string(),  // Convert &str to String
    &String::from("green"), // Create a String and pass a reference to it
    "blue"   // Pass a string slice directly
    );
}