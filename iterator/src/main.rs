fn print_colors(colors: Vec<String>) {
    // for color in colors.iter() {
    //     println!("{:#?}", color);
    // }
    colors.iter().for_each(|color| println!("{:#?}, {:#?}", color, color));
}

fn main() {
    let colors = vec![
        String::from("red"),
        String::from("green"),
        String::from("blue")
    ];

    //let mut colors_iter = colors.iter();
    print_colors(colors);
    
}
