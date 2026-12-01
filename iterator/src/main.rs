//
fn explode_colors(colors: &[String]) -> Vec<Vec<String>> {
    colors
    .iter()
    .map(|color| color.chars().map(|c| c.to_string()).collect())
    .collect()
}

fn main() {
    let colors = vec![
        String::from("red"),
        String::from("green"),
        String::from("blue")
    ];

    let exploded_colors = explode_colors(&colors);
    println!("{:#?}", exploded_colors);
}
