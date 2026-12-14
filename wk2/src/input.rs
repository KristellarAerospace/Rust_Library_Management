//! Reading values from the console.

use std::io::{self, BufRead, Write};
use std::str::FromStr;

/// Prints `label` and reads one trimmed line. End of input is an error, so that
/// the menus cannot loop forever on a closed stream.
pub fn prompt(label: &str) -> io::Result<String> {
    print!("{label}: ");
    io::stdout().flush()?;
    let mut line = String::new();
    if io::stdin().lock().read_line(&mut line)? == 0 {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    Ok(line.trim().to_string())
}

/// Asks until the input parses as `T`.
pub fn prompt_parsed<T: FromStr>(label: &str) -> io::Result<T> {
    loop {
        match prompt(label)?.parse() {
            Ok(value) => return Ok(value),
            Err(_) => println!("Invalid number, try again."),
        }
    }
}
