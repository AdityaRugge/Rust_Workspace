fn print_colors(colors: &[String]) {
   println!("Colors: {:?}", colors);
    
}

fn main() {
    let colors = vec![
        String::from("red"),
        String::from("green"),
        String::from("blue")
    ];

    //let mut colors_iter = colors.iter();
    print_colors(&colors[1..3]);
    
}
