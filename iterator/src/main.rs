
fn shorten_colors(colors: &mut Vec<String>) {
   colors.iter_mut().for_each(|color| color.truncate(1));
}                                   

fn main() {
    let mut colors = vec![
        String::from("red"),
        String::from("green"),
        String::from("blue")
    ];

    shorten_colors(&mut colors);
    println!("Shortened colors: {:#?}", colors);
}
