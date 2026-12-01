// This function takes a mutable reference to a vector of strings and returns a new vector containing the uppercase versions of the strings in the original vector.
fn move_colors(vec_a: Vec<String>, vec_b: &mut Vec<String>) {
    vec_a.into_iter().for_each(|color| vec_b.push(color));
}

fn main() {
    let colors = vec![
        String::from("red"),
        String::from("green"),
        String::from("blue")
    ];

    let mut new_colors = Vec::new();
    move_colors(colors, &mut new_colors);
    println!("New colors: {:#?}", new_colors);
}
