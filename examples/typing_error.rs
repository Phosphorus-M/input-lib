use input_lib::{ParseLineError, input};
use std::num::ParseIntError;

fn main() {
    let age: Result<u8, ParseLineError<ParseIntError>> = input!("Enter your age: ");

    let age = age.expect("The age is required, please enter the number");

    println!("Your age is {age}");
}
