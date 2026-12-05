use crate::book::{Book, BookStatus};
use crate::errors::LibraryError;

/// Manages the library's collection of books using an owned `Vec<Book>`.
#[derive(Debug, Default)]
pub struct Inventory {
    books: Vec<Book>,
}

impl Inventory {
    /// Creates an empty inventory.
    pub const fn new() -> Self {
        Self { books: Vec::new() }
    }

    /// Initializes the inventory with the five required sample book records.
    pub fn with_sample_data() -> Self {
        let mut inventory = Self::new();
        let sample_records = [
            (
                101,
                "Rust Programming",
                "Steve Klabnik",
                "Programming",
                BookStatus::Available,
            ),
            (
                102,
                "Clean Code",
                "Robert Martin",
                "Software",
                BookStatus::Issued,
            ),
            (
                103,
                "The Pragmatic Programmer",
                "David Thomas",
                "Technology",
                BookStatus::Issued,
            ),
            (
                104,
                "Java Complete Reference",
                "Herbert Schildt",
                "Programming",
                BookStatus::Available,
            ),
            (
                105,
                "Database Systems",
                "Abraham Silberschatz",
                "Database",
                BookStatus::Available,
            ),
        ];

        for (id, title, author, category, status) in sample_records {
            let result = inventory.add_book(id, title, author, category, status);
            debug_assert!(
                result.is_ok(),
                "Built-in sample record with ID {id} failed validation: {result:?}"
            );
        }

        inventory
    }

    /// Adds a new validated book to the inventory, rejecting duplicate IDs and invalid fields.
    pub fn add_book(
        &mut self,
        id: u32,
        title: &str,
        author: &str,
        category: &str,
        status: BookStatus,
    ) -> Result<(), LibraryError> {
        if self.books.iter().any(|book| book.id() == id) {
            return Err(LibraryError::DuplicateBookId(id));
        }

        let book = Book::new(id, title, author, category, status)?;
        self.books.push(book);
        Ok(())
    }

    /// Returns an immutable slice of all books in the inventory for read-only display.
    pub fn all_books(&self) -> &[Book] {
        &self.books
    }

    /// Searches for a book by its unique ID, returning an immutable reference if found.
    pub fn find_by_id(&self, id: u32) -> Option<&Book> {
        self.books.iter().find(|book| book.id() == id)
    }

    /// Searches for a book by its unique ID, returning a mutable reference for in-place updates.
    pub fn find_by_id_mut(&mut self, id: u32) -> Option<&mut Book> {
        self.books.iter_mut().find(|book| book.id() == id)
    }

    /// Performs a case-insensitive substring search by book title, returning immutable references.
    pub fn search_by_title(&self, query: &str) -> Vec<&Book> {
        let normalized_query = query.trim().to_lowercase();
        if normalized_query.is_empty() {
            return Vec::new();
        }

        self.books
            .iter()
            .filter(|book| book.title().to_lowercase().contains(&normalized_query))
            .collect()
    }

    /// Updates one or more fields (title, author, category) of an existing book.
    ///
    /// Verifies that the book exists first, then validates all supplied values before mutating
    /// so failed updates never leave the record partially modified.
    pub fn update_book(
        &mut self,
        id: u32,
        new_title: Option<&str>,
        new_author: Option<&str>,
        new_category: Option<&str>,
    ) -> Result<&Book, LibraryError> {
        let book = self
            .find_by_id_mut(id)
            .ok_or(LibraryError::BookNotFound(id))?;

        let validated_title = match new_title {
            Some(title) => {
                let trimmed = title.trim();
                if trimmed.is_empty() {
                    return Err(LibraryError::EmptyTitle);
                }
                Some(trimmed)
            }
            None => None,
        };

        let validated_author = match new_author {
            Some(author) => {
                let trimmed = author.trim();
                if trimmed.is_empty() {
                    return Err(LibraryError::EmptyAuthor);
                }
                Some(trimmed)
            }
            None => None,
        };

        let validated_category = match new_category {
            Some(category) => {
                let trimmed = category.trim();
                if trimmed.is_empty() {
                    return Err(LibraryError::EmptyCategory);
                }
                Some(trimmed)
            }
            None => None,
        };

        if let Some(title) = validated_title {
            book.update_title(title)?;
        }
        if let Some(author) = validated_author {
            book.update_author(author)?;
        }
        if let Some(category) = validated_category {
            book.update_category(category)?;
        }

        Ok(book)
    }

    /// Issues a book by ID if its status is `Available`.
    pub fn issue_book(&mut self, id: u32) -> Result<(), LibraryError> {
        let book = self
            .find_by_id_mut(id)
            .ok_or(LibraryError::BookNotFound(id))?;
        book.issue()
    }

    /// Returns a book by ID if its status is `Issued`.
    pub fn return_book(&mut self, id: u32) -> Result<(), LibraryError> {
        let book = self
            .find_by_id_mut(id)
            .ok_or(LibraryError::BookNotFound(id))?;
        book.return_book()
    }

    /// Removes a book by ID if it is `Available` or in `Maintenance`.
    ///
    /// Ownership & Memory: `Vec::remove` transfers ownership of the `Book` out of the
    /// `Vec<Book>` to the caller and shifts subsequent elements left to keep storage
    /// contiguous. Once the returned `Book` goes out of scope, its owned `String` fields
    /// (`title`, `author`, `category`) are automatically dropped and their heap memory freed.
    pub fn remove_book(&mut self, id: u32) -> Result<Book, LibraryError> {
        let index = self
            .books
            .iter()
            .position(|book| book.id() == id)
            .ok_or(LibraryError::BookNotFound(id))?;

        if !self.books[index].is_removable() {
            return Err(LibraryError::CannotRemoveIssuedBook(id));
        }

        Ok(self.books.remove(index))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample_data_initialization() {
        let inventory = Inventory::with_sample_data();
        assert_eq!(inventory.all_books().len(), 5);

        let expected = [
            (
                101,
                "Rust Programming",
                "Steve Klabnik",
                "Programming",
                BookStatus::Available,
            ),
            (
                102,
                "Clean Code",
                "Robert Martin",
                "Software",
                BookStatus::Issued,
            ),
            (
                103,
                "The Pragmatic Programmer",
                "David Thomas",
                "Technology",
                BookStatus::Issued,
            ),
            (
                104,
                "Java Complete Reference",
                "Herbert Schildt",
                "Programming",
                BookStatus::Available,
            ),
            (
                105,
                "Database Systems",
                "Abraham Silberschatz",
                "Database",
                BookStatus::Available,
            ),
        ];

        for (id, title, author, category, status) in expected {
            let Some(book) = inventory.find_by_id(id) else {
                panic!("Expected sample book with ID {id} to exist");
            };
            assert_eq!(book.id(), id);
            assert_eq!(book.title(), title);
            assert_eq!(book.author(), author);
            assert_eq!(book.category(), category);
            assert_eq!(book.status(), status);
        }
    }

    #[test]
    fn test_add_book_success() {
        let mut inventory = Inventory::new();
        let result = inventory.add_book(
            201,
            "  Programming Rust  ",
            "  Jim Blandy  ",
            "  Programming  ",
            BookStatus::Available,
        );

        assert_eq!(result, Ok(()));
        assert_eq!(inventory.all_books().len(), 1);

        let Some(book) = inventory.find_by_id(201) else {
            panic!("Expected book 201 to exist after add_book");
        };
        assert_eq!(book.title(), "Programming Rust");
        assert_eq!(book.author(), "Jim Blandy");
        assert_eq!(book.category(), "Programming");
        assert_eq!(book.status(), BookStatus::Available);
    }

    #[test]
    fn test_add_duplicate_book_id_fails() {
        let mut inventory = Inventory::with_sample_data();
        let result = inventory.add_book(
            101,
            "Duplicate Book",
            "Some Author",
            "Programming",
            BookStatus::Available,
        );

        assert_eq!(result, Err(LibraryError::DuplicateBookId(101)));
        assert_eq!(inventory.all_books().len(), 5);
    }

    #[test]
    fn test_add_book_with_zero_id_fails() {
        let mut inventory = Inventory::new();
        let result = inventory.add_book(
            0,
            "Valid Title",
            "Valid Author",
            "Programming",
            BookStatus::Available,
        );

        assert_eq!(result, Err(LibraryError::InvalidBookId("0".to_string())));
        assert!(inventory.all_books().is_empty());
    }

    #[test]
    fn test_add_book_with_empty_title_fails() {
        let mut inventory = Inventory::new();
        let result = inventory.add_book(
            202,
            "   ",
            "Valid Author",
            "Programming",
            BookStatus::Available,
        );

        assert_eq!(result, Err(LibraryError::EmptyTitle));
        assert!(inventory.all_books().is_empty());
    }

    #[test]
    fn test_add_book_with_empty_author_fails() {
        let mut inventory = Inventory::new();
        let result =
            inventory.add_book(203, "Valid Title", "", "Programming", BookStatus::Available);

        assert_eq!(result, Err(LibraryError::EmptyAuthor));
        assert!(inventory.all_books().is_empty());
    }

    #[test]
    fn test_add_book_with_empty_category_fails() {
        let mut inventory = Inventory::new();
        let result = inventory.add_book(
            204,
            "Valid Title",
            "Valid Author",
            "  ",
            BookStatus::Available,
        );

        assert_eq!(result, Err(LibraryError::EmptyCategory));
        assert!(inventory.all_books().is_empty());
    }

    #[test]
    fn test_search_existing_book_by_id() {
        let inventory = Inventory::with_sample_data();
        let Some(book) = inventory.find_by_id(103) else {
            panic!("Expected book 103 to be found");
        };

        assert_eq!(book.title(), "The Pragmatic Programmer");
        assert_eq!(book.author(), "David Thomas");
    }

    #[test]
    fn test_search_nonexistent_book_by_id() {
        let inventory = Inventory::with_sample_data();
        assert!(inventory.find_by_id(999).is_none());
    }

    #[test]
    fn test_search_by_title_case_insensitive() {
        let inventory = Inventory::with_sample_data();
        let results = inventory.search_by_title("CLEAN CODE");

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id(), 102);
        assert_eq!(results[0].title(), "Clean Code");
    }

    #[test]
    fn test_search_by_title_partial_and_empty_query() {
        let inventory = Inventory::with_sample_data();

        let partial = inventory.search_by_title("program");
        assert_eq!(partial.len(), 2);
        assert_eq!(partial[0].id(), 101);
        assert_eq!(partial[1].id(), 103);

        assert!(inventory.search_by_title("Nonexistent Title").is_empty());
        assert!(inventory.search_by_title("   ").is_empty());
    }

    #[test]
    fn test_update_title_success() {
        let mut inventory = Inventory::with_sample_data();
        let result = inventory.update_book(104, Some("Java Reference 12th Ed."), None, None);
        assert!(result.is_ok());

        let Some(book) = inventory.find_by_id(104) else {
            panic!("Expected book 104 to exist");
        };
        assert_eq!(book.title(), "Java Reference 12th Ed.");
        assert_eq!(book.author(), "Herbert Schildt");
        assert_eq!(book.category(), "Programming");
    }

    #[test]
    fn test_update_author_success() {
        let mut inventory = Inventory::with_sample_data();
        let result = inventory.update_book(104, None, Some("Herbert Schildt Jr."), None);
        assert!(result.is_ok());

        let Some(book) = inventory.find_by_id(104) else {
            panic!("Expected book 104 to exist");
        };
        assert_eq!(book.title(), "Java Complete Reference");
        assert_eq!(book.author(), "Herbert Schildt Jr.");
    }

    #[test]
    fn test_update_category_success() {
        let mut inventory = Inventory::with_sample_data();
        let result = inventory.update_book(104, None, None, Some("Software Engineering"));
        assert!(result.is_ok());

        let Some(book) = inventory.find_by_id(104) else {
            panic!("Expected book 104 to exist");
        };
        assert_eq!(book.category(), "Software Engineering");
    }

    #[test]
    fn test_update_nonexistent_book_fails() {
        let mut inventory = Inventory::with_sample_data();

        assert_eq!(
            inventory.update_book(999, Some("Valid Title"), None, None),
            Err(LibraryError::BookNotFound(999))
        );
        // Nonexistent ID must take precedence over invalid field values.
        assert_eq!(
            inventory.update_book(999, Some("   "), None, None),
            Err(LibraryError::BookNotFound(999))
        );
    }

    #[test]
    fn test_update_book_atomic_rollback_on_invalid_field() {
        let mut inventory = Inventory::with_sample_data();

        // Valid title paired with empty author must fail without modifying the title.
        let result = inventory.update_book(101, Some("New Rust Title"), Some("   "), None);
        assert_eq!(result, Err(LibraryError::EmptyAuthor));

        let Some(book) = inventory.find_by_id(101) else {
            panic!("Expected book 101 to exist");
        };
        assert_eq!(book.title(), "Rust Programming");
        assert_eq!(book.author(), "Steve Klabnik");

        // Valid title + author paired with empty category must also roll back cleanly.
        let result_cat =
            inventory.update_book(101, Some("New Title"), Some("New Author"), Some(""));
        assert_eq!(result_cat, Err(LibraryError::EmptyCategory));

        let Some(book_after) = inventory.find_by_id(101) else {
            panic!("Expected book 101 to exist");
        };
        assert_eq!(book_after.title(), "Rust Programming");
        assert_eq!(book_after.author(), "Steve Klabnik");
        assert_eq!(book_after.category(), "Programming");
    }

    #[test]
    fn test_issue_available_book_success() {
        let mut inventory = Inventory::with_sample_data();
        assert_eq!(inventory.issue_book(101), Ok(()));
        assert_eq!(
            inventory.find_by_id(101).map(Book::status),
            Some(BookStatus::Issued)
        );
    }

    #[test]
    fn test_issue_already_issued_book_fails() {
        let mut inventory = Inventory::with_sample_data();
        assert_eq!(
            inventory.issue_book(102),
            Err(LibraryError::BookAlreadyIssued(102))
        );
        assert_eq!(
            inventory.find_by_id(102).map(Book::status),
            Some(BookStatus::Issued)
        );
    }

    #[test]
    fn test_issue_maintenance_book_fails() {
        let mut inventory = Inventory::new();
        assert_eq!(
            inventory.add_book(
                302,
                "Computer Networks",
                "Andrew Tanenbaum",
                "Networking",
                BookStatus::Maintenance,
            ),
            Ok(())
        );
        assert_eq!(
            inventory.issue_book(302),
            Err(LibraryError::BookUnderMaintenance(302))
        );
        assert_eq!(
            inventory.find_by_id(302).map(Book::status),
            Some(BookStatus::Maintenance)
        );
    }

    #[test]
    fn test_return_issued_book_success() {
        let mut inventory = Inventory::with_sample_data();
        assert_eq!(inventory.return_book(102), Ok(()));
        assert_eq!(
            inventory.find_by_id(102).map(Book::status),
            Some(BookStatus::Available)
        );
    }

    #[test]
    fn test_return_non_issued_book_fails() {
        let mut inventory = Inventory::with_sample_data();
        assert_eq!(
            inventory.add_book(
                303,
                "Compilers",
                "Alfred Aho",
                "Computer Science",
                BookStatus::Maintenance,
            ),
            Ok(())
        );

        assert_eq!(
            inventory.return_book(101),
            Err(LibraryError::BookNotIssued(101))
        );
        assert_eq!(
            inventory.return_book(303),
            Err(LibraryError::BookNotIssued(303))
        );
    }

    #[test]
    fn test_issue_and_return_nonexistent_book_fails() {
        let mut inventory = Inventory::with_sample_data();
        assert_eq!(
            inventory.issue_book(888),
            Err(LibraryError::BookNotFound(888))
        );
        assert_eq!(
            inventory.return_book(888),
            Err(LibraryError::BookNotFound(888))
        );
    }

    #[test]
    fn test_remove_available_book_success() {
        let mut inventory = Inventory::with_sample_data();
        let removed = inventory.remove_book(101);

        let Ok(book) = removed else {
            panic!("Expected available book 101 to be removed");
        };
        assert_eq!(book.id(), 101);
        assert_eq!(book.title(), "Rust Programming");
        assert!(inventory.find_by_id(101).is_none());
        assert_eq!(inventory.all_books().len(), 4);
    }

    #[test]
    fn test_remove_maintenance_book_success() {
        let mut inventory = Inventory::new();
        assert_eq!(
            inventory.add_book(
                301,
                "Operating Systems",
                "Andrew Tanenbaum",
                "Systems",
                BookStatus::Maintenance,
            ),
            Ok(())
        );

        let Ok(removed) = inventory.remove_book(301) else {
            panic!("Expected maintenance book 301 to be removed");
        };
        assert_eq!(removed.id(), 301);
        assert!(inventory.find_by_id(301).is_none());
    }

    #[test]
    fn test_remove_issued_book_fails() {
        let mut inventory = Inventory::with_sample_data();
        assert_eq!(
            inventory.remove_book(102),
            Err(LibraryError::CannotRemoveIssuedBook(102))
        );
        assert!(inventory.find_by_id(102).is_some());
        assert_eq!(inventory.all_books().len(), 5);
    }

    #[test]
    fn test_remove_nonexistent_book_fails() {
        let mut inventory = Inventory::with_sample_data();
        assert_eq!(
            inventory.remove_book(999),
            Err(LibraryError::BookNotFound(999))
        );
    }
}
