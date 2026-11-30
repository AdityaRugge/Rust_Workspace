use std::fs;

fn string_test(a: String, b: &String, c: &str) {

}

fn main() {
    string_test(
        String::from("red"),
        &String::from("green"),
        &String::from("blue")   
    );
}