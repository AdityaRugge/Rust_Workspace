   // Function to shorten the colors in the given slice                              
fn to_uppercase(colors: &mut [String]) ->Vec<String> {
    colors
        .iter_mut()
        .map(|color| color.to_uppercase())
        .collect()
}

fn main() {
    let mut colors = vec![
        String::from("red"),
        String::from("green"),
        String::from("blue")
    ];

    let uppercased_colors = to_uppercase(&mut colors);
    println!("Uppercased colors: {:#?}", uppercased_colors);
}
