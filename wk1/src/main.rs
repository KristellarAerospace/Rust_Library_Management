//! Library Inventory Management System.

use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::io::{self, BufRead, Write};

// ============================================================
// Errors
// ============================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LibraryError {
    DuplicateId(u32),
    EmptyTitle,
    EmptyAuthor,
    InvalidId(String),
    NotFound(u32),
    AlreadyIssued(u32),
    UnderMaintenance(u32),
    NotIssued(u32),
    CannotRemoveIssued(u32),
}

impl fmt::Display for LibraryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateId(id) => write!(f, "A book with ID {id} already exists."),
            Self::EmptyTitle => write!(f, "Book title cannot be empty."),
            Self::EmptyAuthor => write!(f, "Author name cannot be empty."),
            Self::InvalidId(input) => {
                write!(
                    f,
                    "Invalid Book ID '{input}'. Enter a whole number from 0 to {}.",
                    u32::MAX
                )
            }
            Self::NotFound(id) => write!(f, "No book found with ID {id}."),
            Self::AlreadyIssued(id) => write!(f, "Book {id} is already issued."),
            Self::UnderMaintenance(id) => {
                write!(f, "Book {id} is under maintenance and cannot be issued.")
            }
            Self::NotIssued(id) => write!(f, "Book {id} is not issued, so it cannot be returned."),
            Self::CannotRemoveIssued(id) => {
                write!(f, "Book {id} is currently issued and cannot be removed.")
            }
        }
    }
}

impl std::error::Error for LibraryError {}

// ============================================================
// Books
// ============================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookStatus {
    Available,
    Issued,
    Maintenance,
}

impl fmt::Display for BookStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Available => "Available",
            Self::Issued => "Issued",
            Self::Maintenance => "Maintenance",
        };
        f.pad(name)
    }
}

/// Create books with `Book::new` and change them with its methods, which
/// validate the values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Book {
    id: u32,
    title: String,
    author: String,
    category: String,
    status: BookStatus,
}

/// Requested changes to a book. `None` means "keep the current value".
#[derive(Debug, Default)]
pub struct BookUpdate {
    pub title: Option<String>,
    pub author: Option<String>,
    pub category: Option<String>,
}

/// Trims `value` and rejects it with `error` if nothing is left.
fn required(value: &str, error: LibraryError) -> Result<String, LibraryError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        Err(error)
    } else {
        Ok(trimmed.to_string())
    }
}

impl Book {
    /// Creates a validated book. The strings are only borrowed; the book
    /// stores its own trimmed copies.
    pub fn new(
        id: u32,
        title: &str,
        author: &str,
        category: &str,
        status: BookStatus,
    ) -> Result<Self, LibraryError> {
        Ok(Self {
            id,
            title: required(title, LibraryError::EmptyTitle)?,
            author: required(author, LibraryError::EmptyAuthor)?,
            category: category.trim().to_string(),
            status,
        })
    }

    pub fn id(&self) -> u32 {
        self.id
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn author(&self) -> &str {
        &self.author
    }

    pub fn category(&self) -> &str {
        &self.category
    }

    pub fn status(&self) -> BookStatus {
        self.status
    }

    /// Case-insensitive partial match on the title.
    pub fn title_contains(&self, query: &str) -> bool {
        self.title.to_lowercase().contains(&query.to_lowercase())
    }

    /// Applies all the changes, or none of them if any value is invalid.
    pub fn update(&mut self, changes: BookUpdate) -> Result<(), LibraryError> {
        let title = changes
            .title
            .map(|t| required(&t, LibraryError::EmptyTitle))
            .transpose()?;
        let author = changes
            .author
            .map(|a| required(&a, LibraryError::EmptyAuthor))
            .transpose()?;

        if let Some(title) = title {
            self.title = title;
        }
        if let Some(author) = author {
            self.author = author;
        }
        if let Some(category) = changes.category {
            self.category = category.trim().to_string();
        }
        Ok(())
    }

    pub fn issue(&mut self) -> Result<(), LibraryError> {
        match self.status {
            BookStatus::Available => {
                self.status = BookStatus::Issued;
                Ok(())
            }
            BookStatus::Issued => Err(LibraryError::AlreadyIssued(self.id)),
            BookStatus::Maintenance => Err(LibraryError::UnderMaintenance(self.id)),
        }
    }

    pub fn return_book(&mut self) -> Result<(), LibraryError> {
        match self.status {
            BookStatus::Issued => {
                self.status = BookStatus::Available;
                Ok(())
            }
            BookStatus::Available | BookStatus::Maintenance => {
                Err(LibraryError::NotIssued(self.id))
            }
        }
    }
}

impl fmt::Display for Book {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "ID: {} | Title: {} | Author: {} | Category: {} | Status: {}",
            self.id, self.title, self.author, self.category, self.status
        )
    }
}

// ============================================================
// Library
// ============================================================

/// Books are keyed by ID, which gives fast lookup and unique IDs.
#[derive(Debug, Default)]
pub struct Library {
    books: HashMap<u32, Book>,
}

impl Library {
    pub fn new() -> Self {
        Self::default()
    }

    /// A library preloaded with the sample records from the problem statement.
    pub fn with_sample_books() -> Result<Self, LibraryError> {
        use BookStatus::{Available, Issued};

        let samples = [
            (
                101,
                "Rust Programming",
                "Steve Klabnik",
                "Programming",
                Available,
            ),
            (102, "Clean Code", "Robert Martin", "Software", Issued),
            (
                103,
                "The Pragmatic Programmer",
                "David Thomas",
                "Technology",
                Issued,
            ),
            (
                104,
                "Java Complete Reference",
                "Herbert Schildt",
                "Programming",
                Available,
            ),
            (
                105,
                "Database Systems",
                "Abraham Silberschatz",
                "Database",
                Available,
            ),
        ];

        let mut library = Self::new();
        for (id, title, author, category, status) in samples {
            library.add_book(Book::new(id, title, author, category, status)?)?;
        }
        Ok(library)
    }

    /// Takes ownership of `book` and moves it into the collection.
    pub fn add_book(&mut self, book: Book) -> Result<(), LibraryError> {
        if self.books.contains_key(&book.id()) {
            return Err(LibraryError::DuplicateId(book.id()));
        }
        self.books.insert(book.id(), book);
        Ok(())
    }

    /// All books, borrowed and sorted by ID.
    pub fn all_books(&self) -> Vec<&Book> {
        let mut books: Vec<&Book> = self.books.values().collect();
        books.sort_by_key(|book| book.id());
        books
    }

    pub fn find_by_id(&self, id: u32) -> Option<&Book> {
        self.books.get(&id)
    }

    /// Books whose title contains `query`, sorted by ID. A blank query
    /// matches nothing.
    pub fn search_by_title(&self, query: &str) -> Vec<&Book> {
        let query = query.trim();
        if query.is_empty() {
            return Vec::new();
        }
        self.all_books()
            .into_iter()
            .filter(|book| book.title_contains(query))
            .collect()
    }

    fn book_mut(&mut self, id: u32) -> Result<&mut Book, LibraryError> {
        self.books.get_mut(&id).ok_or(LibraryError::NotFound(id))
    }

    pub fn update_book(&mut self, id: u32, changes: BookUpdate) -> Result<(), LibraryError> {
        self.book_mut(id)?.update(changes)
    }

    pub fn issue_book(&mut self, id: u32) -> Result<(), LibraryError> {
        self.book_mut(id)?.issue()
    }

    pub fn return_book(&mut self, id: u32) -> Result<(), LibraryError> {
        self.book_mut(id)?.return_book()
    }

    /// Removes a book and moves ownership of it to the caller.
    pub fn remove_book(&mut self, id: u32) -> Result<Book, LibraryError> {
        let status = self
            .find_by_id(id)
            .ok_or(LibraryError::NotFound(id))?
            .status();
        if status == BookStatus::Issued {
            return Err(LibraryError::CannotRemoveIssued(id));
        }
        self.books.remove(&id).ok_or(LibraryError::NotFound(id))
    }
}

// ============================================================
// Command-line interface
// ============================================================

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

// ============================================================
// Entry point
// ============================================================

fn main() -> Result<(), Box<dyn Error>> {
    let mut library = Library::with_sample_books()?;
    run(
        &mut library,
        &mut io::stdin().lock(),
        &mut io::stdout().lock(),
    )?;
    Ok(())
}

// ============================================================
// Tests
// ============================================================

#[cfg(test)]
fn book(id: u32, title: &str, status: BookStatus) -> Book {
    Book::new(id, title, "Author", "Category", status).expect("valid test book")
}

#[cfg(test)]
fn library_with(status: BookStatus) -> Library {
    let mut library = Library::new();
    library
        .add_book(book(1, "Rust Programming", status))
        .unwrap();
    library
}

#[test]
fn adds_a_book() {
    let library = library_with(BookStatus::Available);
    assert_eq!(library.all_books().len(), 1);
    assert_eq!(library.find_by_id(1).unwrap().title(), "Rust Programming");
}

#[test]
fn rejects_duplicate_id_and_keeps_original() {
    let mut library = library_with(BookStatus::Available);
    let result = library.add_book(book(1, "Other", BookStatus::Available));
    assert_eq!(result, Err(LibraryError::DuplicateId(1)));
    assert_eq!(library.find_by_id(1).unwrap().title(), "Rust Programming");
}

#[test]
fn rejects_empty_title() {
    let result = Book::new(1, "   ", "Author", "Category", BookStatus::Available);
    assert_eq!(result, Err(LibraryError::EmptyTitle));
}

#[test]
fn rejects_empty_author() {
    let result = Book::new(1, "Title", "", "Category", BookStatus::Available);
    assert_eq!(result, Err(LibraryError::EmptyAuthor));
}

#[test]
fn finds_an_existing_book_by_id_and_title() {
    let library = library_with(BookStatus::Available);
    assert!(library.find_by_id(1).is_some());
    assert_eq!(library.search_by_title("rust")[0].id(), 1);
}

#[test]
fn does_not_find_a_missing_book() {
    let library = library_with(BookStatus::Available);
    assert!(library.find_by_id(99).is_none());
    assert!(library.search_by_title("Haskell").is_empty());
    assert!(library.search_by_title("  ").is_empty());
}

#[test]
fn issues_an_available_book() {
    let mut library = library_with(BookStatus::Available);
    assert_eq!(library.issue_book(1), Ok(()));
    assert_eq!(library.find_by_id(1).unwrap().status(), BookStatus::Issued);
}

#[test]
fn prevents_issuing_an_issued_book() {
    let mut library = library_with(BookStatus::Issued);
    assert_eq!(library.issue_book(1), Err(LibraryError::AlreadyIssued(1)));
}

#[test]
fn prevents_issuing_a_book_under_maintenance() {
    let mut library = library_with(BookStatus::Maintenance);
    assert_eq!(
        library.issue_book(1),
        Err(LibraryError::UnderMaintenance(1))
    );
}

#[test]
fn returns_an_issued_book() {
    let mut library = library_with(BookStatus::Issued);
    assert_eq!(library.return_book(1), Ok(()));
    assert_eq!(
        library.find_by_id(1).unwrap().status(),
        BookStatus::Available
    );
}

#[test]
fn prevents_returning_a_book_that_is_not_issued() {
    for status in [BookStatus::Available, BookStatus::Maintenance] {
        let mut library = library_with(status);
        assert_eq!(library.return_book(1), Err(LibraryError::NotIssued(1)));
    }
}

#[test]
fn removes_available_and_maintenance_books() {
    for status in [BookStatus::Available, BookStatus::Maintenance] {
        let mut library = library_with(status);
        assert_eq!(library.remove_book(1).unwrap().id(), 1);
        assert!(library.find_by_id(1).is_none());
    }
}

#[test]
fn does_not_remove_issued_or_missing_books() {
    let mut library = library_with(BookStatus::Issued);
    assert_eq!(
        library.remove_book(1),
        Err(LibraryError::CannotRemoveIssued(1))
    );
    assert_eq!(library.remove_book(99), Err(LibraryError::NotFound(99)));
    assert!(library.find_by_id(1).is_some());
}

#[test]
fn invalid_update_changes_nothing() {
    let mut library = library_with(BookStatus::Available);
    let changes = BookUpdate {
        title: Some("New Title".to_string()),
        author: Some("  ".to_string()),
        category: None,
    };
    assert_eq!(
        library.update_book(1, changes),
        Err(LibraryError::EmptyAuthor)
    );
    assert_eq!(library.find_by_id(1).unwrap().title(), "Rust Programming");
}

#[test]
fn rejects_invalid_ids() {
    for input in ["", "abc", "-1", "1.5", "4294967296"] {
        assert!(matches!(parse_id(input), Err(LibraryError::InvalidId(_))));
    }
    assert_eq!(parse_id(" 101 "), Ok(101));
}

#[test]
fn menu_survives_bad_input_and_end_of_input() {
    let mut library = Library::new();
    // Bad choice, bad ID, non-UTF-8 bytes, then input ends in the middle of "add".
    let mut input: &[u8] = b"9\n5\nabc\n\xff\n1\n7\n";
    let mut output = Vec::new();
    run(&mut library, &mut input, &mut output).unwrap();
    let text = String::from_utf8(output).unwrap();
    assert!(text.contains("Invalid menu selection"));
    assert!(text.contains("Invalid Book ID 'abc'"));
    assert!(library.all_books().is_empty());
}
