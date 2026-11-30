use std::fs;

// This function takes three parameters: a String, a reference to a String, and a string slice (&str).
/* The difference between a String and a &str is that 
a String is an owned, mutable string, 
while a &str is an immutable string slice. */

fn string_test(a: String, b: &String, c: &str) { 

}

fn main() {
    string_test(
        String::from("red"),
        &String::from("green"),
        &String::from("blue")   
    );
}