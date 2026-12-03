//! The inventory: a collection of books and the operations on it.

use std::collections::HashMap;

use crate::book::{Book, BookStatus, BookUpdate};
use crate::error::LibraryError;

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
