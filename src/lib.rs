use std::{
    error::Error,
    fmt,
    io::{self, BufRead, Write},
    str::FromStr,
};

/// Prints a prompt with `print!`, then reads and parses one line from stdin
/// with [`parse_line`].
///
/// With no arguments it is the same as calling [`parse_line`].
///
/// # Usage
/// ```no_run
/// use input_lib::input;
///
/// // No prompt
/// let text: String = input!().unwrap();
///
/// // With prompt
/// let name: String = input!("Enter your name: ").unwrap();
///
/// // Formatted prompt
/// let user = "Alice";
/// let age: u8 = input!("Enter {user}'s age: ").unwrap();
/// ```
#[macro_export]
macro_rules! input {
    () => {
        $crate::parse_line()
    };
    ($($arg:tt)*) => {{
        ::std::print!($($arg)*);
        $crate::parse_line()
    }};
}

/// Prints a prompt on its own line with `println!`, then reads and parses one
/// line from stdin with [`parse_line`].
///
/// # Usage
/// ```no_run
/// use input_lib::inputln;
///
/// let line: String = inputln!("What's your favorite color?").unwrap();
/// ```
#[macro_export]
macro_rules! inputln {
    () => {{
        ::std::println!();
        $crate::parse_line()
    }};
    ($($arg:tt)*) => {{
        ::std::println!($($arg)*);
        $crate::parse_line()
    }};
}

/// Reads one line from stdin and parses it.
///
/// Stdout is flushed first, so text from `print!` shows up before the read.
/// The line is trimmed with [`str::trim`], which removes whitespace at both
/// ends, including the `\n` or `\r\n` line ending, and is then parsed once. So
/// `" 42 "` reads as `42` and `"  Bob  "` as a `String` reads as `"Bob"`. A last
/// line with no line ending is still read, and the read after it returns
/// [`ParseLineError::Eof`]. Like [`BufRead::read_line`], a line has no length
/// limit.
///
/// Calling `parse_line` won't return (may deadlock or panic) when the caller is
/// already holding a stdin lock, because `parse_line` locks stdin a second time
/// on the same thread. Stdin stays locked while `T::from_str` runs.
///
/// Mirrors the unstable `std::io::parse_line`
/// ([rust-lang/rust#167662](https://github.com/rust-lang/rust/pull/167662)).
///
/// # Errors
///
/// - [`ParseLineError::Io`] if flushing stdout or reading stdin fails. A line
///   that is not valid UTF-8 is an `Io` error of kind `InvalidData`. This
///   variant never means end of input.
/// - [`ParseLineError::Eof`] if stdin is at end of input.
/// - [`ParseLineError::Parse`] if the line does not parse into `T`. The line has
///   already been consumed, so the next call reads the next line.
///
/// # Usage
/// ```no_run
/// print!("Guess a number: ");
/// let guess: u32 = input_lib::parse_line().unwrap();
/// ```
pub fn parse_line<T: FromStr>() -> Result<T, ParseLineError<T::Err>> {
    io::stdout().flush().map_err(ParseLineError::Io)?;
    parse_line_from(&mut io::stdin().lock())
}

fn parse_line_from<R: BufRead + ?Sized, T: FromStr>(
    reader: &mut R,
) -> Result<T, ParseLineError<T::Err>> {
    let mut line = String::new();
    if reader.read_line(&mut line).map_err(ParseLineError::Io)? == 0 {
        return Err(ParseLineError::Eof);
    }
    line.trim().parse().map_err(ParseLineError::Parse)
}

/// The error returned by [`parse_line`], [`input!`] and [`inputln!`].
///
/// Mirrors the unstable `std::io::ParseLineError`.
#[derive(Debug)]
pub enum ParseLineError<E> {
    /// Either reading stdin failed, or flushing stdout failed.
    /// This variant never means end of input.
    Io(io::Error),
    /// The line could not be parsed into the requested type.
    /// The line has already been consumed, so the next call reads the next line.
    Parse(E),
    /// Input ended before a line was read.
    /// This is the only way end of input is reported.
    Eof,
}

impl<E: fmt::Display> fmt::Display for ParseLineError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // The io::Error is exposed through `source()`, so it isn't repeated here.
            ParseLineError::Io(_) => f.write_str("I/O error while getting input"),
            ParseLineError::Parse(e) => write!(f, "failed to parse input: {e}"),
            ParseLineError::Eof => f.write_str("unexpected end of input"),
        }
    }
}

impl<E: fmt::Display + fmt::Debug> Error for ParseLineError<E> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ParseLineError::Io(e) => Some(e),
            ParseLineError::Parse(_) | ParseLineError::Eof => None,
        }
    }
}

/// Lets `?` turn a [`ParseLineError`] into an [`io::Error`] in a function
/// returning [`io::Result`].
///
/// - [`ParseLineError::Io`] passes through unchanged.
/// - [`ParseLineError::Parse`] becomes an error of kind
///   [`io::ErrorKind::InvalidData`] that holds the parse error.
/// - [`ParseLineError::Eof`] becomes an error of kind
///   [`io::ErrorKind::UnexpectedEof`].
impl<E> From<ParseLineError<E>> for io::Error
where
    E: Into<Box<dyn Error + Send + Sync>>,
{
    fn from(err: ParseLineError<E>) -> Self {
        match err {
            ParseLineError::Io(e) => e,
            ParseLineError::Parse(e) => io::Error::new(io::ErrorKind::InvalidData, e),
            ParseLineError::Eof => {
                io::Error::new(io::ErrorKind::UnexpectedEof, "unexpected end of input")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::Cursor, num::ParseIntError};

    #[test]
    fn parses_and_trims() {
        let mut reader = Cursor::new(" 42 \r\nhello world\n");
        let n: u32 = parse_line_from(&mut reader).unwrap();
        let s: String = parse_line_from(&mut reader).unwrap();
        assert_eq!(n, 42);
        assert_eq!(s, "hello world");
    }

    #[test]
    fn last_line_without_newline() {
        let mut reader = Cursor::new("7");
        let n: i64 = parse_line_from(&mut reader).unwrap();
        assert_eq!(n, 7);
    }

    #[test]
    fn empty_line_is_empty_string() {
        let mut reader = Cursor::new("\n");
        let s: String = parse_line_from(&mut reader).unwrap();
        assert_eq!(s, "");
    }

    #[test]
    fn eof() {
        let mut reader = Cursor::new("");
        let res: Result<u8, _> = parse_line_from(&mut reader);
        assert!(matches!(res, Err(ParseLineError::Eof)));
    }

    #[test]
    fn parse_error_consumes_line() {
        let mut reader = Cursor::new("abc\n5\n");
        let first: Result<u8, ParseLineError<ParseIntError>> = parse_line_from(&mut reader);
        let second: u8 = parse_line_from(&mut reader).unwrap();
        assert!(matches!(first, Err(ParseLineError::Parse(_))));
        assert_eq!(second, 5);
    }

    #[test]
    fn blank_line_is_parse_error_not_eof() {
        let mut reader = Cursor::new("\n");
        let res: Result<u32, _> = parse_line_from(&mut reader);
        assert!(matches!(res, Err(ParseLineError::Parse(_))));
    }

    #[test]
    fn trims_every_type() {
        let mut reader = Cursor::new("  Bob  \r\n\t 3 \r");
        let s: String = parse_line_from(&mut reader).unwrap();
        let n: u8 = parse_line_from(&mut reader).unwrap();
        assert_eq!(s, "Bob");
        assert_eq!(n, 3);
    }

    #[test]
    fn display_and_source() {
        let io_err: ParseLineError<ParseIntError> = ParseLineError::Io(io::Error::other("boom"));
        assert_eq!(io_err.to_string(), "I/O error while getting input");
        assert_eq!(io_err.source().unwrap().to_string(), "boom");

        let parse = ParseLineError::Parse("x".parse::<u8>().unwrap_err());
        assert!(parse.to_string().starts_with("failed to parse input: "));
        assert!(parse.source().is_none());

        let eof = ParseLineError::<ParseIntError>::Eof;
        assert_eq!(eof.to_string(), "unexpected end of input");
        assert!(eof.source().is_none());
    }

    #[test]
    fn into_io_error() {
        let eof: io::Error = ParseLineError::<ParseIntError>::Eof.into();
        assert_eq!(eof.kind(), io::ErrorKind::UnexpectedEof);

        let parse: io::Error = ParseLineError::Parse("x".parse::<u8>().unwrap_err()).into();
        assert_eq!(parse.kind(), io::ErrorKind::InvalidData);
    }
}
