//! Week 1, Assignment B: Library Inventory Management System.
//!
//! I kept it to one file: the model (`Book`, `BookStatus`, `LibError`) and the
//! `Library` store sit up top, the menu loop sits under them, and the tests are
//! at the bottom. `Library` never prints anything. It only hands back `Option`s
//! and `Result`s, and the menu decides what to show, so I can test it directly.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::fmt;
use std::io::{self, Write};

/// Where a copy physically is right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookStatus {
    Available,
    Issued,
    Maintenance,
}

/// One book record. The fields are private so a `Book` can only be built through
/// `Book::new`, which means it can never hold an empty title or author.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Book {
    id: u32,
    title: String,
    author: String,
    category: String,
    status: BookStatus,
}

/// Everything that can go wrong. The menu prints these and keeps running, so none of them is fatal.
#[derive(Debug, PartialEq, Eq)]
pub enum LibError {
    DuplicateId(u32),
    EmptyTitle,
    EmptyAuthor,
    InvalidId(String),
    NotFound(u32),
    NoTitleMatch(String),
    CannotIssue(u32, BookStatus),
    NotIssued(u32, BookStatus),
    RemoveIssued(u32),
    InvalidChoice(String),
}

impl fmt::Display for LibError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::DuplicateId(id) => write!(f, "a book with ID {id} already exists"),
            Self::EmptyTitle => write!(f, "title cannot be empty"),
            Self::EmptyAuthor => write!(f, "author name cannot be empty"),
            Self::InvalidId(s) => write!(
                f,
                "'{s}' is not a valid book ID (expected a positive number)"
            ),
            Self::NotFound(id) => write!(f, "no book with ID {id}"),
            Self::NoTitleMatch(q) => write!(f, "no book title contains '{q}'"),
            Self::CannotIssue(id, s) => {
                write!(f, "book {id} is {s:?}, only Available books can be issued")
            }
            Self::NotIssued(id, s) => write!(
                f,
                "book {id} is {s:?}, not Issued, so it cannot be returned"
            ),
            Self::RemoveIssued(id) => {
                write!(f, "book {id} is issued, return it before removing it")
            }
            Self::InvalidChoice(c) => write!(f, "'{c}' is not a menu option"),
        }
    }
}

impl std::error::Error for LibError {}

impl Book {
    /// Builds a book once the inputs are trimmed and checked.
    ///
    /// # Errors
    /// `EmptyTitle` or `EmptyAuthor` if either one is blank after trimming.
    pub fn new(
        id: u32,
        title: &str,
        author: &str,
        category: &str,
        status: BookStatus,
    ) -> Result<Self, LibError> {
        let (title, author) = (title.trim(), author.trim());
        if title.is_empty() {
            return Err(LibError::EmptyTitle);
        }
        if author.is_empty() {
            return Err(LibError::EmptyAuthor);
        }
        Ok(Self {
            id,
            title: title.into(),
            author: author.into(),
            category: category.trim().into(),
            status,
        })
    }

    pub fn id(&self) -> u32 {
        self.id
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn status(&self) -> BookStatus {
        self.status
    }
}

impl fmt::Display for Book {
    // One fixed-width row. Status goes last because derived `Debug` ignores width padding.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{:<6}{:<28}{:<22}{:<14}{:?}",
            self.id, self.title, self.author, self.category, self.status
        )
    }
}

const HEADER: &str = "ID    Title                       Author                Category      Status";

/// The inventory, keyed by book ID.
///
/// I picked a `BTreeMap` over a `Vec` because lookup, insert and remove by ID are
/// O(log n) instead of a linear scan, duplicate IDs are caught by the key itself,
/// and iteration is already sorted by ID, so "display all" needs no sort.
#[derive(Debug, Default)]
pub struct Library {
    books: BTreeMap<u32, Book>,
}

impl Library {
    /// The five records from the assignment sheet, so the menu has something to work on.
    pub fn sample() -> Self {
        use BookStatus::*;
        let seed = [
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
        // The seed is hard-coded and known to be valid, so I build the structs directly instead of going through `Book::new`.
        let books = seed.map(|(id, t, a, c, status)| {
            (
                id,
                Book {
                    id,
                    title: t.into(),
                    author: a.into(),
                    category: c.into(),
                    status,
                },
            )
        });
        Self {
            books: books.into(),
        }
    }

    /// Takes ownership of `book` and stores it.
    ///
    /// # Errors
    /// `DuplicateId` if the ID is taken. The book is then dropped and the existing one stays untouched.
    pub fn add(&mut self, book: Book) -> Result<(), LibError> {
        match self.books.entry(book.id) {
            Entry::Occupied(_) => Err(LibError::DuplicateId(book.id)),
            Entry::Vacant(slot) => {
                slot.insert(book);
                Ok(())
            }
        }
    }

    /// Borrows every book in ID order. Nothing gets copied.
    pub fn iter(&self) -> impl Iterator<Item = &Book> {
        self.books.values()
    }

    /// Returns `None` when the ID doesn't exist. The caller turns that into an error if it needs one.
    pub fn find(&self, id: u32) -> Option<&Book> {
        self.books.get(&id)
    }

    /// Case-insensitive substring search over titles. It returns references, not copies.
    pub fn search_title(&self, query: &str) -> Vec<&Book> {
        // I lowercase the query once here, not once per book inside the filter.
        let q = query.trim().to_lowercase();
        self.iter()
            .filter(|b| b.title.to_lowercase().contains(&q))
            .collect()
    }

    /// Overwrites title, author and category. A blank argument keeps the current
    /// value, so a blank title or author can never get past this.
    ///
    /// # Errors
    /// `NotFound` if there is no book with this ID.
    pub fn update(
        &mut self,
        id: u32,
        title: &str,
        author: &str,
        category: &str,
    ) -> Result<(), LibError> {
        let b = self.books.get_mut(&id).ok_or(LibError::NotFound(id))?;
        // These are three disjoint field borrows, so the borrow checker allows them in one array.
        for (field, new) in [
            (&mut b.title, title),
            (&mut b.author, author),
            (&mut b.category, category),
        ] {
            let new = new.trim();
            if !new.is_empty() {
                *field = new.into();
            }
        }
        Ok(())
    }

    /// Available -> Issued.
    ///
    /// # Errors
    /// `NotFound`, or `CannotIssue` if the book is already issued or in maintenance.
    pub fn issue(&mut self, id: u32) -> Result<(), LibError> {
        let b = self.books.get_mut(&id).ok_or(LibError::NotFound(id))?;
        match b.status {
            BookStatus::Available => {
                b.status = BookStatus::Issued;
                Ok(())
            }
            s => Err(LibError::CannotIssue(id, s)),
        }
    }

    /// Issued -> Available.
    ///
    /// # Errors
    /// `NotFound`, or `NotIssued` if the book isn't out.
    pub fn return_book(&mut self, id: u32) -> Result<(), LibError> {
        let b = self.books.get_mut(&id).ok_or(LibError::NotFound(id))?;
        match b.status {
            BookStatus::Issued => {
                b.status = BookStatus::Available;
                Ok(())
            }
            s => Err(LibError::NotIssued(id, s)),
        }
    }

    /// Takes the book out of the map and gives it to the caller.
    ///
    /// Ownership: `BTreeMap::remove` moves the `Book`, with its three heap `String`s,
    /// out of the map and into the returned value. The map stops owning it and no
    /// reference into the map can still point at it, because `&mut self` already
    /// ruled out any live borrows. The caller now owns it, and its memory is freed
    /// when that value goes out of scope. There is no copy and no clone.
    ///
    /// # Errors
    /// `NotFound`, or `RemoveIssued` if the book is still issued.
    pub fn remove(&mut self, id: u32) -> Result<Book, LibError> {
        // `entry` checks the status and removes the book with a single tree lookup.
        match self.books.entry(id) {
            Entry::Vacant(_) => Err(LibError::NotFound(id)),
            Entry::Occupied(e) if e.get().status == BookStatus::Issued => {
                Err(LibError::RemoveIssued(id))
            }
            Entry::Occupied(e) => Ok(e.remove()),
        }
    }
}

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

/// Prints `prompt` and reads one trimmed line.
fn ask(prompt: &str) -> String {
    print!("{prompt}");
    io::stdout().flush().ok();
    let mut line = String::new();
    // EOF (Ctrl-D, or piped input running out) means nobody is left to answer, so I exit instead of looping forever.
    if io::stdin().read_line(&mut line).unwrap_or(0) == 0 {
        println!();
        std::process::exit(0);
    }
    line.trim().to_owned()
}

/// Reads a book ID. Anything that isn't a `u32`, including negatives and words, becomes `InvalidId`.
fn ask_id() -> Result<u32, LibError> {
    let s = ask("Book ID: ");
    s.parse().map_err(|_| LibError::InvalidId(s))
}

/// Joins rows under the header. It only borrows the books.
fn table<'a>(books: impl IntoIterator<Item = &'a Book>) -> String {
    books
        .into_iter()
        .fold(HEADER.to_owned(), |out, b| format!("{out}\n{b}"))
}

/// Runs one menu choice and returns the text to print. Every failure comes back as a `LibError` for `main` to show.
fn run(lib: &mut Library, choice: &str) -> Result<String, LibError> {
    Ok(match choice {
        "1" => {
            let book = Book::new(
                ask_id()?,
                &ask("Title: "),
                &ask("Author: "),
                &ask("Category: "),
                BookStatus::Available,
            )?;
            let id = book.id;
            lib.add(book)?; // `book` moves into the library here, so I copied the `u32` id out first.
            format!("Book {id} added.")
        }
        "2" if lib.iter().next().is_none() => "The library is empty.".into(),
        "2" => table(lib.iter()),
        "3" => match ask("Search by 1) ID  2) Title: ").as_str() {
            "1" => {
                let id = ask_id()?;
                table(Some(lib.find(id).ok_or(LibError::NotFound(id))?))
            }
            "2" => {
                let q = ask("Title contains: ");
                let hits = lib.search_title(&q);
                if hits.is_empty() {
                    return Err(LibError::NoTitleMatch(q));
                }
                table(hits)
            }
            other => return Err(LibError::InvalidChoice(other.into())),
        },
        "4" => {
            let id = ask_id()?;
            // I check the ID before asking for three fields, so the user doesn't type them for nothing.
            lib.find(id).ok_or(LibError::NotFound(id))?;
            println!("Leave a field blank to keep its current value.");
            lib.update(
                id,
                &ask("New title: "),
                &ask("New author: "),
                &ask("New category: "),
            )?;
            format!("Book {id} updated.")
        }
        "5" => {
            let id = ask_id()?;
            lib.issue(id)?;
            format!("Book {id} issued.")
        }
        "6" => {
            let id = ask_id()?;
            lib.return_book(id)?;
            format!("Book {id} returned.")
        }
        "7" => {
            let gone = lib.remove(ask_id()?)?;
            format!("Removed '{}'.", gone.title) // `gone` is dropped at the end of this arm, which frees it.
        }
        other => return Err(LibError::InvalidChoice(other.into())),
    })
}

fn main() {
    let mut lib = Library::sample();
    loop {
        println!("{MENU}");
        match ask("Enter your choice: ").as_str() {
            "8" => break println!("Goodbye."),
            choice => match run(&mut lib, choice) {
                Ok(msg) => println!("{msg}"),
                Err(e) => println!("Error: {e}"),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::BookStatus::*;
    use super::*;

    fn book(id: u32, title: &str) -> Book {
        Book::new(id, title, "Someone", "Misc", Available).unwrap()
    }

    #[test]
    fn add_book_succeeds() {
        let mut lib = Library::default();
        assert_eq!(lib.add(book(1, "Dune")), Ok(()));
        assert_eq!(lib.find(1).map(Book::title), Some("Dune"));
    }

    #[test]
    fn duplicate_id_is_rejected_and_original_kept() {
        let mut lib = Library::sample();
        assert_eq!(
            lib.add(book(101, "Impostor")),
            Err(LibError::DuplicateId(101))
        );
        assert_eq!(lib.find(101).unwrap().title(), "Rust Programming");
    }

    #[test]
    fn blank_title_or_author_is_rejected() {
        assert_eq!(
            Book::new(1, "   ", "A", "C", Available),
            Err(LibError::EmptyTitle)
        );
        assert_eq!(
            Book::new(1, "T", "", "C", Available),
            Err(LibError::EmptyAuthor)
        );
    }

    #[test]
    fn search_existing_and_missing_by_id() {
        let lib = Library::sample();
        assert_eq!(lib.find(103).unwrap().title(), "The Pragmatic Programmer");
        assert!(lib.find(999).is_none());
    }

    #[test]
    fn title_search_is_case_insensitive_partial() {
        let lib = Library::sample();
        let ids: Vec<u32> = lib.search_title("PROGRAM").iter().map(|b| b.id()).collect();
        assert_eq!(ids, [101, 103]);
        assert!(lib.search_title("cooking").is_empty());
    }

    #[test]
    fn update_changes_only_non_blank_fields() {
        let mut lib = Library::sample();
        lib.update(104, "Java: The Complete Reference", "", " ")
            .unwrap();
        let b = lib.find(104).unwrap();
        assert_eq!(
            (b.title(), b.author.as_str(), b.category.as_str()),
            (
                "Java: The Complete Reference",
                "Herbert Schildt",
                "Programming"
            )
        );
        assert_eq!(lib.update(7, "x", "y", "z"), Err(LibError::NotFound(7)));
    }

    #[test]
    fn issue_available_book_succeeds() {
        let mut lib = Library::sample();
        assert_eq!(lib.issue(101), Ok(()));
        assert_eq!(lib.find(101).unwrap().status(), Issued);
    }

    #[test]
    fn issuing_issued_or_missing_book_fails() {
        let mut lib = Library::sample();
        assert_eq!(lib.issue(102), Err(LibError::CannotIssue(102, Issued)));
        assert_eq!(lib.issue(999), Err(LibError::NotFound(999)));
    }

    #[test]
    fn return_issued_book_succeeds() {
        let mut lib = Library::sample();
        assert_eq!(lib.return_book(102), Ok(()));
        assert_eq!(lib.find(102).unwrap().status(), Available);
    }

    #[test]
    fn returning_unissued_book_fails() {
        let mut lib = Library::sample();
        assert_eq!(
            lib.return_book(101),
            Err(LibError::NotIssued(101, Available))
        );
    }

    #[test]
    fn remove_respects_status() {
        let mut lib = Library::sample();
        lib.add(Book::new(200, "Broken Spine", "X", "Y", Maintenance).unwrap())
            .unwrap();
        assert_eq!(lib.remove(102), Err(LibError::RemoveIssued(102)));
        assert_eq!(lib.remove(200).unwrap().title(), "Broken Spine");
        assert_eq!(lib.remove(105).map(|b| b.id()), Ok(105));
        assert_eq!(lib.remove(105), Err(LibError::NotFound(105)));
        assert_eq!(lib.iter().count(), 4);
    }
}
