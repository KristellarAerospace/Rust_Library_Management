// Library Inventory Management System  (Rust Week 1 - Assignment B)
//
// Only Week 1 topics are used: structs, enums, match, impl blocks, String, Vec,
// Option, Result, the ? operator, ownership, borrowing, slices, loops and unit tests.

use std::io;

// =====================================================================
// Q1 - DATA MODEL
// =====================================================================

// The three states of a book.
enum BookStatus {
    Available,
    Issued,
    Maintenance,
}

struct Book {
    id: u32,
    title: String,
    author: String,
    category: String,
    status: BookStatus,
}

impl Book {
    // Builds a new book. Takes &str (borrowed text) and makes its own owned Strings.
    fn new(id: u32, title: &str, author: &str, category: &str, status: BookStatus) -> Book {
        Book {
            id,
            title: title.trim().to_string(),
            author: author.trim().to_string(),
            category: category.trim().to_string(),
            status,
        }
    }

    // &self = we only BORROW the book, we don't take it.
    fn is_issued(&self) -> bool {
        match self.status {
            BookStatus::Issued => true,
            _ => false,
        }
    }

    // Turns the enum into text so it can be printed.
    fn status_text(&self) -> String {
        match self.status {
            BookStatus::Available => "Available".to_string(),
            BookStatus::Issued => "Issued".to_string(),
            BookStatus::Maintenance => "Maintenance".to_string(),
        }
    }

    fn print_row(&self) {
        println!(
            "{:<6} {:<28} {:<24} {:<14} {}",
            self.id,
            self.title,
            self.author,
            self.category,
            self.status_text()
        );
    }
}

fn print_header() {
    println!("{:<6} {:<28} {:<24} {:<14} {}", "ID", "Title", "Author", "Category", "Status");
    println!("--------------------------------------------------------------------------------");
}

// =====================================================================
// Q7 - ERRORS (every failure case is one variant of this enum)
// =====================================================================

enum LibraryError {
    DuplicateId(u32),
    EmptyTitle,
    EmptyAuthor,
    BookNotFound(u32),
    AlreadyIssued(u32),
    NotIssued(u32),
    UnderMaintenance(u32),
    CannotRemoveIssued(u32),
}

impl LibraryError {
    // Gives a friendly message for each error.
    fn message(&self) -> String {
        match self {
            LibraryError::DuplicateId(id) => format!("A book with ID {} already exists.", id),
            LibraryError::EmptyTitle => format!("Book title cannot be empty."),
            LibraryError::EmptyAuthor => format!("Author name cannot be empty."),
            LibraryError::BookNotFound(id) => format!("No book found with ID {}.", id),
            LibraryError::AlreadyIssued(id) => format!("Book {} is already issued.", id),
            LibraryError::NotIssued(id) => format!("Book {} is not issued, so it cannot be returned.", id),
            LibraryError::UnderMaintenance(id) => format!("Book {} is under maintenance and cannot be issued.", id),
            LibraryError::CannotRemoveIssued(id) => format!("Book {} is currently issued and cannot be removed.", id),
        }
    }
}

// Small checking functions. They return Result so callers can use the ? operator.
fn check_title(title: &str) -> Result<(), LibraryError> {
    if title.trim().is_empty() {
        return Err(LibraryError::EmptyTitle);
    }
    Ok(())
}

fn check_author(author: &str) -> Result<(), LibraryError> {
    if author.trim().is_empty() {
        return Err(LibraryError::EmptyAuthor);
    }
    Ok(())
}

// =====================================================================
// Q2 to Q6 - INVENTORY (owns all the books in a Vec)
// =====================================================================

struct Inventory {
    books: Vec<Book>,
}

impl Inventory {
    fn new() -> Inventory {
        Inventory { books: Vec::new() }
    }

    // The 5 sample records from the question paper.
    fn sample() -> Inventory {
        let mut inv = Inventory::new();
        inv.books.push(Book::new(101, "Rust Programming", "Steve Klabnik", "Programming", BookStatus::Available));
        inv.books.push(Book::new(102, "Clean Code", "Robert Martin", "Software", BookStatus::Issued));
        inv.books.push(Book::new(103, "The Pragmatic Programmer", "David Thomas", "Technology", BookStatus::Issued));
        inv.books.push(Book::new(104, "Java Complete Reference", "Herbert Schildt", "Programming", BookStatus::Available));
        inv.books.push(Book::new(105, "Database Systems", "Abraham Silberschatz", "Database", BookStatus::Available));
        inv
    }

    // Finds the position of a book in the Vec. Some(position) or None.
    fn find_index(&self, id: u32) -> Option<usize> {
        let mut i = 0;
        while i < self.books.len() {
            if self.books[i].id == id {
                return Some(i);
            }
            i += 1;
        }
        None
    }

    // ---------- Q2: add and display ----------

    // `book` is passed BY VALUE: ownership MOVES into this function and then into the Vec.
    fn add_book(&mut self, book: Book) -> Result<(), LibraryError> {
        check_title(&book.title)?; // ? returns the error early if the check fails
        check_author(&book.author)?;

        match self.find_index(book.id) {
            Some(_) => return Err(LibraryError::DuplicateId(book.id)),
            None => {}
        }

        self.books.push(book); // book moved into the Vec
        Ok(())
    }

    // Returns a SLICE (a borrowed view of the Vec). Nothing is copied or moved.
    fn all_books(&self) -> &[Book] {
        &self.books[..]
    }

    // ---------- Q3: search and update ----------

    // Returns Option<&Book>: a borrowed reference if found, None if not.
    fn find_by_id(&self, id: u32) -> Option<&Book> {
        match self.find_index(id) {
            Some(i) => Some(&self.books[i]),
            None => None,
        }
    }

    // Returns a Vec of references to every book whose title contains the keyword.
    fn search_by_title(&self, keyword: &str) -> Vec<&Book> {
        let keyword = keyword.trim().to_lowercase(); // shadowing: new `keyword`
        let mut found = Vec::new();
        for book in &self.books {
            if book.title.to_lowercase().contains(&keyword) {
                found.push(book); // pushes a reference, the Book is not moved
            }
        }
        found
    }

    // Some(text) = change this field, None = keep the old value.
    fn update_book(
        &mut self,
        id: u32,
        new_title: Option<String>,
        new_author: Option<String>,
        new_category: Option<String>,
    ) -> Result<(), LibraryError> {
        // check everything first so a bad input never half-updates a book
        match &new_title {
            Some(t) => check_title(t)?,
            None => {}
        }
        match &new_author {
            Some(a) => check_author(a)?,
            None => {}
        }

        let index = match self.find_index(id) {
            Some(i) => i,
            None => return Err(LibraryError::BookNotFound(id)),
        };

        match new_title {
            Some(t) => self.books[index].title = t.trim().to_string(),
            None => {}
        }
        match new_author {
            Some(a) => self.books[index].author = a.trim().to_string(),
            None => {}
        }
        match new_category {
            Some(c) => self.books[index].category = c.trim().to_string(),
            None => {}
        }
        Ok(())
    }

    // ---------- Q4: issue and return (state transitions) ----------

    fn issue_book(&mut self, id: u32) -> Result<(), LibraryError> {
        let index = match self.find_index(id) {
            Some(i) => i,
            None => return Err(LibraryError::BookNotFound(id)),
        };
        match self.books[index].status {
            BookStatus::Available => {
                self.books[index].status = BookStatus::Issued;
                Ok(())
            }
            BookStatus::Issued => Err(LibraryError::AlreadyIssued(id)),
            BookStatus::Maintenance => Err(LibraryError::UnderMaintenance(id)),
        }
    }

    fn return_book(&mut self, id: u32) -> Result<(), LibraryError> {
        let index = match self.find_index(id) {
            Some(i) => i,
            None => return Err(LibraryError::BookNotFound(id)),
        };
        if self.books[index].is_issued() {
            self.books[index].status = BookStatus::Available;
            Ok(())
        } else {
            Err(LibraryError::NotIssued(id))
        }
    }

    // ---------- Q5: remove ----------

    // Vec::remove MOVES the Book out of the Vec and we hand it back to the caller.
    // So ownership goes: Vec  ->  return value  ->  caller. If the caller doesn't
    // keep it, Rust drops (frees) the book automatically at the end of its scope.
    fn remove_book(&mut self, id: u32) -> Result<Book, LibraryError> {
        let index = match self.find_index(id) {
            Some(i) => i,
            None => return Err(LibraryError::BookNotFound(id)),
        };
        if self.books[index].is_issued() {
            return Err(LibraryError::CannotRemoveIssued(id));
        }
        Ok(self.books.remove(index))
    }
}

// =====================================================================
// MENU (input / output)
// =====================================================================

// Shows a prompt, reads one line and returns it trimmed.
fn read_input(prompt: &str) -> String {
    println!("{}", prompt);
    let mut line = String::new();
    io::stdin().read_line(&mut line).expect("Failed to read input");
    line.trim().to_string()
}

// Reads a number. parse() gives a Result; we turn it into an Option.
// None means "that wasn't a valid ID".
fn read_id(prompt: &str) -> Option<u32> {
    let text = read_input(prompt);
    match text.parse::<u32>() {
        Ok(number) => Some(number),
        Err(_) => None,
    }
}

// Empty text becomes None (meaning "keep the old value").
fn optional(text: String) -> Option<String> {
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

fn print_menu() {
    println!();
    println!("========================================");
    println!("LIBRARY INVENTORY SYSTEM");
    println!("========================================");
    println!("1. Add New Book");
    println!("2. Display All Books");
    println!("3. Search Book");
    println!("4. Update Book Details");
    println!("5. Issue Book");
    println!("6. Return Book");
    println!("7. Remove Book");
    println!("8. Exit");
}

fn add_book_menu(inv: &mut Inventory) {
    let id = match read_id("Enter Book ID:") {
        Some(id) => id,
        None => {
            println!("Error: Book ID must be a positive whole number.");
            return;
        }
    };
    let title = read_input("Enter Title:");
    let author = read_input("Enter Author:");
    let category = read_input("Enter Category:");
    let maintenance = read_input("Is the book under maintenance? (y/n):");

    let status = if maintenance.to_lowercase() == "y" {
        BookStatus::Maintenance
    } else {
        BookStatus::Available
    };

    // `book` is MOVED into add_book, so we cannot use it on the next line.
    let book = Book::new(id, &title, &author, &category, status);
    match inv.add_book(book) {
        Ok(()) => println!("Book added successfully!"),
        Err(e) => println!("Error: {}", e.message()),
    }
}

// Takes &Inventory: display only borrows, it cannot change anything.
fn display_all(inv: &Inventory) {
    let books = inv.all_books();
    if books.len() == 0 {
        println!("No books in the inventory.");
        return;
    }
    print_header();
    for book in books {
        book.print_row();
    }
    println!("Total books: {}", books.len());
}

fn search_menu(inv: &Inventory) {
    println!("1. Search by ID");
    println!("2. Search by Title");
    let choice = read_input("Choice:");

    if choice == "1" {
        match read_id("Enter Book ID:") {
            Some(id) => match inv.find_by_id(id) {
                Some(book) => {
                    print_header();
                    book.print_row();
                }
                None => println!("Book with ID {} does not exist.", id),
            },
            None => println!("Error: Invalid Book ID."),
        }
    } else if choice == "2" {
        let keyword = read_input("Enter title (or part of it):");
        if keyword.is_empty() {
            println!("Error: Search text cannot be empty.");
            return;
        }
        let results = inv.search_by_title(&keyword);
        if results.len() == 0 {
            println!("No books found matching '{}'.", keyword);
        } else {
            print_header();
            for book in results {
                book.print_row();
            }
        }
    } else {
        println!("Invalid search option.");
    }
}

fn update_menu(inv: &mut Inventory) {
    let id = match read_id("Enter Book ID to update:") {
        Some(id) => id,
        None => {
            println!("Error: Invalid Book ID.");
            return;
        }
    };
    match inv.find_by_id(id) {
        Some(_) => {}
        None => {
            println!("Book with ID {} does not exist.", id);
            return;
        }
    }
    println!("(Press Enter to keep the current value)");
    let title = optional(read_input("New Title:"));
    let author = optional(read_input("New Author:"));
    let category = optional(read_input("New Category:"));

    match inv.update_book(id, title, author, category) {
        Ok(()) => println!("Book updated successfully!"),
        Err(e) => println!("Error: {}", e.message()),
    }
}

fn issue_menu(inv: &mut Inventory) {
    match read_id("Enter Book ID to issue:") {
        Some(id) => match inv.issue_book(id) {
            Ok(()) => println!("Book {} issued successfully!", id),
            Err(e) => println!("Error: {}", e.message()),
        },
        None => println!("Error: Invalid Book ID."),
    }
}

fn return_menu(inv: &mut Inventory) {
    match read_id("Enter Book ID to return:") {
        Some(id) => match inv.return_book(id) {
            Ok(()) => println!("Book {} returned successfully!", id),
            Err(e) => println!("Error: {}", e.message()),
        },
        None => println!("Error: Invalid Book ID."),
    }
}

fn remove_menu(inv: &mut Inventory) {
    match read_id("Enter Book ID to remove:") {
        Some(id) => match inv.remove_book(id) {
            // `removed` now OWNS the book. It is dropped when this arm ends.
            Ok(removed) => println!("Removed book: '{}' by {}.", removed.title, removed.author),
            Err(e) => println!("Error: {}", e.message()),
        },
        None => println!("Error: Invalid Book ID."),
    }
}

fn main() {
    let mut inventory = Inventory::sample();

    loop {
        print_menu();
        let choice = read_input("Enter your choice:");

        match choice.as_str() {
            "1" => add_book_menu(&mut inventory),
            "2" => display_all(&inventory),
            "3" => search_menu(&inventory),
            "4" => update_menu(&mut inventory),
            "5" => issue_menu(&mut inventory),
            "6" => return_menu(&mut inventory),
            "7" => remove_menu(&mut inventory),
            "8" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid choice. Please enter a number from 1 to 8."),
        }
    }
}

// =====================================================================
// Q8 - UNIT TESTS  (run with: cargo test)
// =====================================================================

#[cfg(test)]
mod tests {
    use super::*;

    // helper: tells us if a book's status is Issued
    fn status_of(inv: &Inventory, id: u32) -> String {
        match inv.find_by_id(id) {
            Some(book) => book.status_text(),
            None => "missing".to_string(),
        }
    }

    // 1. adding a book
    #[test]
    fn test_add_book_success() {
        let mut inv = Inventory::new();
        let result = inv.add_book(Book::new(1, "Rust Book", "Ferris", "Programming", BookStatus::Available));
        assert!(result.is_ok());
        assert_eq!(inv.all_books().len(), 1);
    }

    // 2. duplicate id
    #[test]
    fn test_add_duplicate_id() {
        let mut inv = Inventory::sample();
        let result = inv.add_book(Book::new(101, "Another", "Someone", "Misc", BookStatus::Available));
        match result {
            Err(LibraryError::DuplicateId(id)) => assert_eq!(id, 101),
            _ => panic!("expected DuplicateId error"),
        }
        assert_eq!(inv.all_books().len(), 5); // nothing was added
    }

    // 3. empty title
    #[test]
    fn test_add_empty_title() {
        let mut inv = Inventory::new();
        let result = inv.add_book(Book::new(1, "   ", "Author", "Misc", BookStatus::Available));
        match result {
            Err(LibraryError::EmptyTitle) => {}
            _ => panic!("expected EmptyTitle error"),
        }
    }

    // extra: empty author
    #[test]
    fn test_add_empty_author() {
        let mut inv = Inventory::new();
        let result = inv.add_book(Book::new(1, "Title", "", "Misc", BookStatus::Available));
        match result {
            Err(LibraryError::EmptyAuthor) => {}
            _ => panic!("expected EmptyAuthor error"),
        }
    }

    // 4. search existing
    #[test]
    fn test_search_existing_book() {
        let inv = Inventory::sample();
        match inv.find_by_id(104) {
            Some(book) => assert_eq!(book.title, "Java Complete Reference"),
            None => panic!("book 104 should exist"),
        }
        assert_eq!(inv.search_by_title("rust").len(), 1);
    }

    // 5. search non-existing
    #[test]
    fn test_search_missing_book() {
        let inv = Inventory::sample();
        assert!(inv.find_by_id(999).is_none());
        assert_eq!(inv.search_by_title("python").len(), 0);
    }

    // 6. issue success
    #[test]
    fn test_issue_book_success() {
        let mut inv = Inventory::sample();
        assert!(inv.issue_book(101).is_ok());
        assert_eq!(status_of(&inv, 101), "Issued");
    }

    // 7. issue already-issued
    #[test]
    fn test_issue_already_issued() {
        let mut inv = Inventory::sample();
        match inv.issue_book(102) {
            Err(LibraryError::AlreadyIssued(id)) => assert_eq!(id, 102),
            _ => panic!("expected AlreadyIssued error"),
        }
    }

    // 8. return success
    #[test]
    fn test_return_book_success() {
        let mut inv = Inventory::sample();
        assert!(inv.return_book(102).is_ok());
        assert_eq!(status_of(&inv, 102), "Available");
    }

    // ---- extra tests ----
    #[test]
    fn test_return_book_not_issued() {
        let mut inv = Inventory::sample();
        match inv.return_book(101) {
            Err(LibraryError::NotIssued(id)) => assert_eq!(id, 101),
            _ => panic!("expected NotIssued error"),
        }
    }

    #[test]
    fn test_remove_issued_book_fails() {
        let mut inv = Inventory::sample();
        match inv.remove_book(102) {
            Err(LibraryError::CannotRemoveIssued(id)) => assert_eq!(id, 102),
            _ => panic!("expected CannotRemoveIssued error"),
        }
        assert_eq!(inv.all_books().len(), 5);
    }

    #[test]
    fn test_remove_available_book() {
        let mut inv = Inventory::sample();
        match inv.remove_book(105) {
            Ok(removed) => assert_eq!(removed.title, "Database Systems"),
            Err(_) => panic!("book 105 should be removable"),
        }
        assert!(inv.find_by_id(105).is_none());
    }

    #[test]
    fn test_remove_missing_book() {
        let mut inv = Inventory::sample();
        match inv.remove_book(999) {
            Err(LibraryError::BookNotFound(id)) => assert_eq!(id, 999),
            _ => panic!("expected BookNotFound error"),
        }
    }

    #[test]
    fn test_maintenance_book_rules() {
        let mut inv = Inventory::new();
        let _ = inv.add_book(Book::new(7, "Old Book", "Anon", "Misc", BookStatus::Maintenance));
        match inv.issue_book(7) {
            Err(LibraryError::UnderMaintenance(id)) => assert_eq!(id, 7),
            _ => panic!("expected UnderMaintenance error"),
        }
        assert!(inv.remove_book(7).is_ok()); // Maintenance books CAN be removed
    }

    #[test]
    fn test_update_book() {
        let mut inv = Inventory::sample();
        let result = inv.update_book(101, Some("Rust, 2nd Ed".to_string()), None, None);
        assert!(result.is_ok());
        match inv.find_by_id(101) {
            Some(book) => {
                assert_eq!(book.title, "Rust, 2nd Ed");
                assert_eq!(book.author, "Steve Klabnik"); // unchanged
            }
            None => panic!("book 101 should exist"),
        }
        assert!(inv.update_book(999, None, None, None).is_err());
    }
}
