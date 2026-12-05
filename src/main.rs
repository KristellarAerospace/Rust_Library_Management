use std::fmt;
use std::io::{self, Write};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
enum BookStatus {
    Available,
    Issued,
    Maintenance,
}

impl fmt::Display for BookStatus {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let status = match self {
            Self::Available => "Available",
            Self::Issued => "Issued",
            Self::Maintenance => "Maintenance",
        };
        formatter.write_str(status)
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Book {
    id: u32,
    title: String,
    author: String,
    category: String,
    status: BookStatus,
}

impl Book {
    fn new(id: u32, title: String, author: String, category: String) -> Self {
        Self {
            id,
            title,
            author,
            category,
            status: BookStatus::Available,
        }
    }

    fn display_details(&self) {
        println!("Book ID: {}", self.id);
        println!("Title: {}", self.title);
        println!("Author: {}", self.author);
        println!("Category: {}", self.category);
        println!("Status: {}", self.status);
    }
}

#[derive(Debug, PartialEq, Eq)]
enum LibraryError {
    DuplicateId(u32),
    EmptyTitle,
    EmptyAuthor,
    NotFound(u32),
    AlreadyIssued(u32),
    NotIssued(u32),
    NotAvailable(u32),
    CannotRemoveIssued(u32),
}

impl fmt::Display for LibraryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateId(id) => write!(formatter, "A book with ID {id} already exists."),
            Self::EmptyTitle => formatter.write_str("Book title cannot be empty."),
            Self::EmptyAuthor => formatter.write_str("Author name cannot be empty."),
            Self::NotFound(id) => write!(formatter, "No book was found with ID {id}."),
            Self::AlreadyIssued(id) => write!(formatter, "Book {id} is already issued."),
            Self::NotIssued(id) => write!(formatter, "Book {id} is not currently issued."),
            Self::NotAvailable(id) => {
                write!(formatter, "Book {id} is not available to issue.")
            }
            Self::CannotRemoveIssued(id) => {
                write!(formatter, "Issued book {id} cannot be removed.")
            }
        }
    }
}

#[derive(Default)]
struct Library {
    books: Vec<Book>,
}

impl Library {
    fn add_book(&mut self, book: Book) -> Result<(), LibraryError> {
        if self.books.iter().any(|existing| existing.id == book.id) {
            return Err(LibraryError::DuplicateId(book.id));
        }
        if book.title.trim().is_empty() {
            return Err(LibraryError::EmptyTitle);
        }
        if book.author.trim().is_empty() {
            return Err(LibraryError::EmptyAuthor);
        }
        self.books.push(book);
        Ok(())
    }

    fn books(&self) -> &[Book] {
        &self.books
    }

    fn find_by_id(&self, id: u32) -> Option<&Book> {
        self.books.iter().find(|book| book.id == id)
    }

    fn search_by_title(&self, title: &str) -> Vec<&Book> {
        let query = title.trim().to_lowercase();
        self.books
            .iter()
            .filter(|book| book.title.to_lowercase().contains(&query))
            .collect()
    }

    fn update_book(
        &mut self,
        id: u32,
        title: Option<String>,
        author: Option<String>,
        category: Option<String>,
    ) -> Result<(), LibraryError> {
        if title.as_ref().is_some_and(|value| value.trim().is_empty()) {
            return Err(LibraryError::EmptyTitle);
        }
        if author.as_ref().is_some_and(|value| value.trim().is_empty()) {
            return Err(LibraryError::EmptyAuthor);
        }

        let book = self
            .books
            .iter_mut()
            .find(|book| book.id == id)
            .ok_or(LibraryError::NotFound(id))?;

        if let Some(title) = title {
            book.title = title.trim().to_owned();
        }
        if let Some(author) = author {
            book.author = author.trim().to_owned();
        }
        if let Some(category) = category {
            book.category = category.trim().to_owned();
        }
        Ok(())
    }

    fn issue_book(&mut self, id: u32) -> Result<(), LibraryError> {
        let book = self
            .books
            .iter_mut()
            .find(|book| book.id == id)
            .ok_or(LibraryError::NotFound(id))?;
        match book.status {
            BookStatus::Available => {
                book.status = BookStatus::Issued;
                Ok(())
            }
            BookStatus::Issued => Err(LibraryError::AlreadyIssued(id)),
            BookStatus::Maintenance => Err(LibraryError::NotAvailable(id)),
        }
    }

    fn return_book(&mut self, id: u32) -> Result<(), LibraryError> {
        let book = self
            .books
            .iter_mut()
            .find(|book| book.id == id)
            .ok_or(LibraryError::NotFound(id))?;
        if book.status != BookStatus::Issued {
            return Err(LibraryError::NotIssued(id));
        }
        book.status = BookStatus::Available;
        Ok(())
    }

    fn remove_book(&mut self, id: u32) -> Result<Book, LibraryError> {
        let index = self
            .books
            .iter()
            .position(|book| book.id == id)
            .ok_or(LibraryError::NotFound(id))?;
        if self.books[index].status == BookStatus::Issued {
            return Err(LibraryError::CannotRemoveIssued(id));
        }
        Ok(self.books.remove(index))
    }
}

fn main() {
    if let Err(error) = run() {
        if error.kind() != io::ErrorKind::UnexpectedEof {
            eprintln!("Input/output error: {error}");
        }
    }
}

fn run() -> io::Result<()> {
    let mut library = Library::default();
    loop {
        println!("\n========================================");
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

        let choice = prompt("Enter your choice: ")?;
        match choice.trim() {
            "1" => add_book_interactive(&mut library)?,
            "2" => display_books(&library),
            "3" => search_books_interactive(&library)?,
            "4" => update_book_interactive(&mut library)?,
            "5" => with_book_id("Enter the book ID to issue: ", |id| {
                show_result(library.issue_book(id), "Book issued successfully.")
            })?,
            "6" => with_book_id("Enter the book ID to return: ", |id| {
                show_result(library.return_book(id), "Book returned successfully.")
            })?,
            "7" => with_book_id("Enter the book ID to remove: ", |id| {
                match library.remove_book(id) {
                    Ok(_removed_book) => println!("Book removed successfully."),
                    Err(error) => println!("{error}"),
                }
            })?,
            "8" => {
                println!("Exiting the system. Goodbye!");
                break;
            }
            _ => println!("Invalid menu selection. Please select 1 to 8."),
        }
    }
    Ok(())
}

fn prompt(message: &str) -> io::Result<String> {
    print!("{message}");
    io::stdout().flush()?;
    let mut input = String::new();
    if io::stdin().read_line(&mut input)? == 0 {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "standard input closed",
        ));
    }
    Ok(input.trim().to_owned())
}

fn read_book_id(message: &str) -> io::Result<Option<u32>> {
    let input = prompt(message)?;
    match input.parse::<u32>() {
        Ok(id) => Ok(Some(id)),
        Err(_) => {
            println!("Invalid Book ID. Please enter a non-negative whole number.");
            Ok(None)
        }
    }
}

fn with_book_id(message: &str, action: impl FnOnce(u32)) -> io::Result<()> {
    if let Some(id) = read_book_id(message)? {
        action(id);
    }
    Ok(())
}

fn show_result(result: Result<(), LibraryError>, success_message: &str) {
    match result {
        Ok(()) => println!("{success_message}"),
        Err(error) => println!("{error}"),
    }
}

fn add_book_interactive(library: &mut Library) -> io::Result<()> {
    let Some(id) = read_book_id("Enter Book ID: ")? else {
        return Ok(());
    };
    let title = prompt("Enter Book Title: ")?;
    let author = prompt("Enter Author Name: ")?;
    let category = prompt("Enter Category: ")?;
    show_result(
        library.add_book(Book::new(id, title, author, category)),
        "Book added successfully.",
    );
    Ok(())
}

fn display_books(library: &Library) {
    if library.books().is_empty() {
        println!("No books are currently in the inventory.");
        return;
    }
    for book in library.books() {
        println!("\n--- Book Details ---");
        book.display_details();
    }
}

fn search_books_interactive(library: &Library) -> io::Result<()> {
    println!("Search by: 1. Book ID  2. Title");
    match prompt("Enter your choice: ")?.as_str() {
        "1" => {
            if let Some(id) = read_book_id("Enter the book ID to search: ")? {
                match library.find_by_id(id) {
                    Some(book) => book.display_details(),
                    None => println!("No book was found with ID {id}."),
                }
            }
        }
        "2" => {
            let title = prompt("Enter a title or part of a title: ")?;
            let matches = library.search_by_title(&title);
            if matches.is_empty() {
                println!("No books were found matching '{title}'.");
            } else {
                for book in matches {
                    println!("\n--- Book Details ---");
                    book.display_details();
                }
            }
        }
        _ => println!("Invalid search selection. Choose 1 or 2."),
    }
    Ok(())
}

fn update_book_interactive(library: &mut Library) -> io::Result<()> {
    let Some(id) = read_book_id("Enter the book ID to update: ")? else {
        return Ok(());
    };
    println!("Leave a field blank to keep its current value.");
    let title = prompt("New title: ")?;
    let author = prompt("New author: ")?;
    let category = prompt("New category: ")?;
    let to_option = |value: String| (!value.is_empty()).then_some(value);
    show_result(
        library.update_book(id, to_option(title), to_option(author), to_option(category)),
        "Book details updated successfully.",
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_book(id: u32) -> Book {
        Book::new(
            id,
            "Rust Programming".to_owned(),
            "Steve Klabnik".to_owned(),
            "Programming".to_owned(),
        )
    }

    fn library_with_book() -> Library {
        let mut library = Library::default();
        library.add_book(sample_book(101)).unwrap();
        library
    }

    #[test]
    fn successfully_adds_a_book() {
        let mut library = Library::default();
        assert_eq!(library.add_book(sample_book(101)), Ok(()));
        assert_eq!(library.books().len(), 1);
    }

    #[test]
    fn rejects_a_duplicate_book_id() {
        let mut library = library_with_book();
        assert_eq!(
            library.add_book(sample_book(101)),
            Err(LibraryError::DuplicateId(101))
        );
    }

    #[test]
    fn rejects_an_empty_title() {
        let mut library = Library::default();
        let book = Book::new(
            102,
            "  ".to_owned(),
            "Author".to_owned(),
            "Category".to_owned(),
        );
        assert_eq!(library.add_book(book), Err(LibraryError::EmptyTitle));
    }

    #[test]
    fn rejects_an_empty_author() {
        let mut library = Library::default();
        let book = Book::new(
            102,
            "Title".to_owned(),
            "  ".to_owned(),
            "Category".to_owned(),
        );
        assert_eq!(library.add_book(book), Err(LibraryError::EmptyAuthor));
    }

    #[test]
    fn finds_an_existing_book_by_id() {
        let library = library_with_book();
        assert_eq!(
            library.find_by_id(101).map(|book| book.title.as_str()),
            Some("Rust Programming")
        );
    }

    #[test]
    fn does_not_find_a_missing_book() {
        let library = library_with_book();
        assert!(library.find_by_id(999).is_none());
    }

    #[test]
    fn successfully_issues_an_available_book() {
        let mut library = library_with_book();
        assert_eq!(library.issue_book(101), Ok(()));
        assert_eq!(library.find_by_id(101).unwrap().status, BookStatus::Issued);
    }

    #[test]
    fn prevents_issuing_an_already_issued_book() {
        let mut library = library_with_book();
        library.issue_book(101).unwrap();
        assert_eq!(
            library.issue_book(101),
            Err(LibraryError::AlreadyIssued(101))
        );
    }

    #[test]
    fn successfully_returns_an_issued_book() {
        let mut library = library_with_book();
        library.issue_book(101).unwrap();
        assert_eq!(library.return_book(101), Ok(()));
        assert_eq!(
            library.find_by_id(101).unwrap().status,
            BookStatus::Available
        );
    }

    #[test]
    fn prevents_removing_an_issued_book() {
        let mut library = library_with_book();
        library.issue_book(101).unwrap();
        assert_eq!(
            library.remove_book(101),
            Err(LibraryError::CannotRemoveIssued(101))
        );
    }

    #[test]
    fn allows_removing_a_book_in_maintenance() {
        let mut library = Library::default();
        let mut book = sample_book(101);
        book.status = BookStatus::Maintenance;
        library.add_book(book).unwrap();
        assert_eq!(
            library.remove_book(101).unwrap().status,
            BookStatus::Maintenance
        );
        assert!(library.find_by_id(101).is_none());
    }

    #[test]
    fn searches_title_case_insensitively() {
        let library = library_with_book();
        assert_eq!(library.search_by_title("rust").len(), 1);
        assert!(library.search_by_title("unmatched").is_empty());
    }
}
