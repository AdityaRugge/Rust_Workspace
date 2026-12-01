// This function takes a mutable reference to a vector of strings and truncates each string to its first two characters.
fn shorten_colors(colors: &mut [String]) {
   colors.iter_mut().for_each(|color| color.truncate(2));
}                                   

fn main() {
    let mut colors = vec![
        String::from("red"),
        String::from("green"),
        String::from("blue")
    ];
// Call the function to shorten the colors
    shorten_colors(&mut colors[1..3]);
    println!("Shortened colors: {:#?}", colors);
}
