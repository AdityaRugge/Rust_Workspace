fn print_colors(colors: &[String]) {
   println!("Colors: {:?}", colors);
    
}

fn main() {
    let colors = vec![
        String::from("red"),
        String::from("green"),
        String::from("blue")
    ];

    //vector slicing
    print_colors(&colors[1..3]);
    
}
