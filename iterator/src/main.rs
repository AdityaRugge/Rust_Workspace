fn main() {
    let colors = vec![
        String::from("red"),
        String::from("green"),
        String::from("blue")
    ];

    let mut colors_iter = colors.iter();

    println!("First color: {:#?}", colors_iter.next());
    println!("Second color: {:#?}", colors_iter.next());
    println!("Third color: {:#?}", colors_iter.next());
}
