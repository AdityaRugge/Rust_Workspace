fn find_color(colors: &[String], color: &str) -> Option<usize> {
    colors
    .iter()
    .find_position(|c| c.contains(color))
    .map_or(
        String::from(fallback_color(color)),
        |c1|c1.to.string()
    )
    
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
