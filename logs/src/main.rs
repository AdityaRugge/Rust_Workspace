use std::fs;
use std::io::Error;

fn main() {
    // let text = fs::read_to_string("logs.txt");

    // println!("{:#?}", text);

    // match divide(5.0, 0.0) {
    //     Ok(result_of_division) => {
    //         println!("{}", result_of_division);
    //     }
    //     Err(what_went_wrong) => {
    //         println!("{}", what_went_wrong);
    //     }
    // }

    let email = "user@example.com";
    match validate_email(email) {
        Ok(()) => println!("Email is valid"),
        Err(e) => eprintln!("Error: {}", e),
    }
}

fn validate_email(email: &str) -> Result<(), Error> {
    if email.contains("@") {
        Ok(())
    } else {
        Err(Error::other("invalid email"))
    }
}

// fn divide(a: f64, b: f64) -> Result<f64, Error> {
//     if b == 0.0 {
//         Err(Error::other("cant divide by 0"))
//     } else {
//         Ok(a / b)
//     }
// }
