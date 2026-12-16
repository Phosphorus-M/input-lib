# Input Lib

A basic library for reading input with prompts and parsing.

This crate implements [RFC 3799](https://github.com/rust-lang/rfcs/pull/3799).
The macros are built on `parse_line`, a copy of the `std::io::parse_line` function
accepted in [libs-team#970](https://github.com/rust-lang/libs-team/issues/970)
(tracking issue [rust-lang/rust#167647](https://github.com/rust-lang/rust/issues/167647)),
so you can use them on nightly Rust after been merged.

## Features
- **`input!`**: `print!` followed by `parse_line()`.
- **`inputln!`**: `println!` followed by `parse_line()`.
- **`parse_line()`**: flushes stdout, reads one line from stdin, trims it and
  parses it into any type that implements `FromStr`.
- **`ParseLineError`**: tells I/O errors, parse errors and end of input apart.

## Usage

### Simple Input

```rust
use std::error::Error;
use input_lib::input;

fn main() -> Result<(), Box<dyn Error>> {
    let name: String = input!("Enter your name: ")?;
    println!("Hello, {}!", name);

    Ok(())
}
```

### Custom Parsing

```rust
#![allow(dead_code)]
use std::str::FromStr;
use input_lib::{input};

#[derive(Debug)]
struct Price {
    currency: String,
    amount: f64,
}

impl FromStr for Price {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split_whitespace().collect();
        if parts.len() != 2 {
            return Err("String must have two parts".to_string());
        }
        let currency = parts[0].to_string();
        let amount = parts[1].parse().unwrap();
        Ok(Price { currency, amount })
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let price: Price = input!("Please enter a price: ")?; 
            // This could fail for example if the input is reading from a pipe and 
            // we delete the file whose descriptor is being read while the
            // program is running
    
    println!("{price:#?}!");

    Ok(())
}
```

### Comprehensive Error Handling

```rust
use input_lib::{input, ParseLineError};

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
```

### Without a prompt

```rust
let n: u32 = input_lib::parse_line()?;
```
