use std::error::Error;
use std::io;

use wk1::cli;
use wk1::library::Library;

fn main() -> Result<(), Box<dyn Error>> {
    let mut library = Library::with_sample_books()?;
    cli::run(
        &mut library,
        &mut io::stdin().lock(),
        &mut io::stdout().lock(),
    )?;
    Ok(())
}
