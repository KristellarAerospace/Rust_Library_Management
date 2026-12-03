//! The menu-driven interface. It is generic over its input and output so that
//! it can be tested without a real terminal.

use std::io::{self, BufRead, Write};

use crate::book::{Book, BookStatus, BookUpdate};
use crate::error::LibraryError;
use crate::library::Library;

const MENU: &str = "
========================================
LIBRARY INVENTORY SYSTEM
========================================
1. Add New Book
2. Display All Books
3. Search Book
4. Update Book Details
5. Issue Book
6. Return Book
7. Remove Book
8. Exit";

/// Parses user input as a Book ID.
pub fn parse_id(input: &str) -> Result<u32, LibraryError> {
    let input = input.trim();
    input
        .parse()
        .map_err(|_| LibraryError::InvalidId(input.to_string()))
}

/// Prints `label` and reads one line. `None` means the input has ended.
fn prompt(
    input: &mut impl BufRead,
    out: &mut impl Write,
    label: &str,
) -> io::Result<Option<String>> {
    write!(out, "{label}")?;
    out.flush()?;
    let mut bytes = Vec::new();
    if input.read_until(b'\n', &mut bytes)? == 0 {
        return Ok(None);
    }
    // Lossy conversion: bytes that are not valid UTF-8 must not end the program.
    Ok(Some(String::from_utf8_lossy(&bytes).trim().to_string()))
}

/// Unwraps a prompt, leaving the current function if the input has ended.
macro_rules! ask {
    ($input:expr, $out:expr, $label:expr) => {
        match prompt($input, $out, $label)? {
            Some(line) => line,
            None => return Ok(()),
        }
    };
}

/// Unwraps a `Result`, printing the error and returning to the menu on failure.
macro_rules! check {
    ($out:expr, $result:expr) => {
        match $result {
            Ok(value) => value,
            Err(error) => {
                writeln!($out, "Error: {error}")?;
                return Ok(());
            }
        }
    };
}

/// Runs the menu loop until the user chooses Exit or the input ends.
pub fn run(
    library: &mut Library,
    input: &mut impl BufRead,
    out: &mut impl Write,
) -> io::Result<()> {
    loop {
        writeln!(out, "{MENU}")?;
        let Some(choice) = prompt(input, out, "Enter your choice: ")? else {
            return Ok(());
        };
        match choice.as_str() {
            "1" => add(library, input, out)?,
            "2" => display_all(library, out)?,
            "3" => search(library, input, out)?,
            "4" => update(library, input, out)?,
            "5" => issue(library, input, out)?,
            "6" => give_back(library, input, out)?,
            "7" => remove(library, input, out)?,
            "8" => {
                writeln!(out, "Goodbye!")?;
                return Ok(());
            }
            _ => writeln!(
                out,
                "Error: Invalid menu selection. Enter a number from 1 to 8."
            )?,
        }
    }
}

fn add(library: &mut Library, input: &mut impl BufRead, out: &mut impl Write) -> io::Result<()> {
    let id = check!(out, parse_id(&ask!(input, out, "Book ID: ")));
    if library.find_by_id(id).is_some() {
        writeln!(out, "Error: {}", LibraryError::DuplicateId(id))?;
        return Ok(());
    }
    let title = ask!(input, out, "Title: ");
    let author = ask!(input, out, "Author: ");
    let category = ask!(input, out, "Category: ");
    let status = match ask!(input, out, "Status (1 = Available, 2 = Maintenance) [1]: ").as_str() {
        "" | "1" => BookStatus::Available,
        "2" => BookStatus::Maintenance,
        _ => {
            writeln!(out, "Error: Invalid status selection.")?;
            return Ok(());
        }
    };
    let book = check!(out, Book::new(id, &title, &author, &category, status));
    check!(out, library.add_book(book));
    writeln!(out, "Book {id} added successfully.")
}

fn print_table(books: &[&Book], out: &mut impl Write) -> io::Result<()> {
    writeln!(
        out,
        "{:<10} {:<30} {:<24} {:<16} Status",
        "ID", "Title", "Author", "Category"
    )?;
    for book in books {
        writeln!(
            out,
            "{:<10} {:<30} {:<24} {:<16} {}",
            book.id(),
            book.title(),
            book.author(),
            book.category(),
            book.status()
        )?;
    }
    Ok(())
}

fn display_all(library: &Library, out: &mut impl Write) -> io::Result<()> {
    let books = library.all_books();
    if books.is_empty() {
        writeln!(out, "The inventory is empty.")
    } else {
        print_table(&books, out)
    }
}

fn search(library: &Library, input: &mut impl BufRead, out: &mut impl Write) -> io::Result<()> {
    match ask!(input, out, "Search by (1 = ID, 2 = Title): ").as_str() {
        "1" => {
            let id = check!(out, parse_id(&ask!(input, out, "Book ID: ")));
            let book = check!(
                out,
                library.find_by_id(id).ok_or(LibraryError::NotFound(id))
            );
            writeln!(out, "{book}")
        }
        "2" => {
            let query = ask!(input, out, "Title (or part of it): ");
            let books = library.search_by_title(&query);
            if books.is_empty() {
                writeln!(out, "No book found with a title matching '{query}'.")
            } else {
                print_table(&books, out)
            }
        }
        _ => writeln!(out, "Error: Invalid search option."),
    }
}

fn update(library: &mut Library, input: &mut impl BufRead, out: &mut impl Write) -> io::Result<()> {
    let id = check!(out, parse_id(&ask!(input, out, "Book ID: ")));
    let book = check!(
        out,
        library.find_by_id(id).ok_or(LibraryError::NotFound(id))
    );
    writeln!(out, "Current: {book}")?;
    writeln!(out, "Press Enter to keep a value.")?;

    // A line holding only spaces is trimmed to empty, so it also keeps the value.
    let keep_if_blank = |s: String| (!s.is_empty()).then_some(s);
    let changes = BookUpdate {
        title: keep_if_blank(ask!(input, out, "New title: ")),
        author: keep_if_blank(ask!(input, out, "New author: ")),
        category: keep_if_blank(ask!(input, out, "New category: ")),
    };
    check!(out, library.update_book(id, changes));
    writeln!(out, "Book {id} updated successfully.")
}

fn issue(library: &mut Library, input: &mut impl BufRead, out: &mut impl Write) -> io::Result<()> {
    let id = check!(out, parse_id(&ask!(input, out, "Book ID: ")));
    check!(out, library.issue_book(id));
    writeln!(out, "Book {id} issued successfully.")
}

fn give_back(
    library: &mut Library,
    input: &mut impl BufRead,
    out: &mut impl Write,
) -> io::Result<()> {
    let id = check!(out, parse_id(&ask!(input, out, "Book ID: ")));
    check!(out, library.return_book(id));
    writeln!(out, "Book {id} returned successfully.")
}

fn remove(library: &mut Library, input: &mut impl BufRead, out: &mut impl Write) -> io::Result<()> {
    let id = check!(out, parse_id(&ask!(input, out, "Book ID: ")));
    let removed = check!(out, library.remove_book(id));
    writeln!(out, "Removed: {removed}")
}
