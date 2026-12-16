use input_lib::{ParseLineError, input};

fn main() {
    let number: i32 = match input!("Please enter a number: ") {
        Ok(value) => value,
        Err(ParseLineError::Eof) => {
            println!("End of input reached.");
            return;
        }
        Err(ParseLineError::Parse(e)) => {
            println!("Failed to parse the input: {e}");
            return;
        }
        Err(ParseLineError::Io(e)) => {
            println!("An I/O error occurred: {e}");
            return;
        }
    };

    println!("You entered: {number}");
}
