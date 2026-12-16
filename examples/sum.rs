use input_lib::{ParseLineError, input, inputln};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let name: String = inputln!("What's your name?")?;

    let mut sum = 0.0;
    loop {
        let price: Result<f64, _> = input!("{name}, enter a price (Ctrl-D to finish): ");
        match price {
            Ok(price) => sum += price,
            Err(ParseLineError::Eof) => break,
            Err(ParseLineError::Parse(e)) => println!("Not a number: {e}"),
            Err(e) => return Err(e.into()),
        }
    }

    println!("\nTotal: {sum}");
    Ok(())
}
