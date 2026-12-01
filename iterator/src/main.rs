fn find_color(colors: &[String], color: &str) -> Option<usize> {
    colors.iter().position(|c| c == color)
}

fn main() {
    let colors = vec![
        String::from("red"),
        String::from("green"),
        String::from("blue")
    ];

    let color_index = find_color(&colors, "green");
    println!("Index of 'green': {:?}", color_index);
}
