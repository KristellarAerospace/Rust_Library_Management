use std::io::{self, Write};

#[derive(Debug, PartialEq)]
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
    fn new(id: u32, title: String, author: String, category: String) -> Self {
        Book {
            id,
            title,
            author,
            category,
            status: BookStatus::Available,
        }
    }

    fn display(&self) {
        println!("Book ID: {}", self.id);
        println!("Title: {}", self.title);
        println!("Author: {}", self.author);
        println!("Category: {}", self.category);
        println!("Status: {:?}", self.status);
        println!("----------------------------------------");
    }
}

fn search_book(books: &Vec<Book>, id: u32) -> Option<&Book> {
    for book in books {
        if book.id == id {
            return Some(book);
        }
    }
    None
}

fn find_book_mut(books: &mut Vec<Book>, id: u32) -> Option<&mut Book> {
    for book in books {
        if book.id == id {
            return Some(book);
        }
    }
    None
}

fn add_book(books: &mut Vec<Book>, book: Book) -> Result<(), String> {
    if search_book(books, book.id).is_some() {
        return Err(String::from("Book ID already exists."));
    }
    if book.title.trim().is_empty() {
        return Err(String::from("Book title cannot be empty."));
    }
    if book.author.trim().is_empty() {
        return Err(String::from("Author name cannot be empty."));
    }

    books.push(book);
    Ok(())
}

fn display_books(books: &Vec<Book>) {
    if books.is_empty() {
        println!("No books in the library.");
    } else {
        for book in books {
            book.display();
        }
    }
}

fn search_by_title(books: &Vec<Book>, title: &str) {
    let mut found = false;
    let title = title.to_lowercase();

    for book in books {
        if book.title.to_lowercase().contains(title.as_str()) {
            book.display();
            found = true;
        }
    }

    if !found {
        println!("Book not found.");
    }
}

fn update_book(
    books: &mut Vec<Book>,
    id: u32,
    field: u32,
    value: String,
) -> Result<(), String> {
    match find_book_mut(books, id) {
        Some(book) => {
            match field {
                1 => {
                    if value.trim().is_empty() {
                        return Err(String::from("Book title cannot be empty."));
                    }
                    book.title = value;
                }
                2 => {
                    if value.trim().is_empty() {
                        return Err(String::from("Author name cannot be empty."));
                    }
                    book.author = value;
                }
                3 => book.category = value,
                _ => return Err(String::from("Invalid update option.")),
            }
            Ok(())
        }
        None => Err(String::from("Book not found.")),
    }
}

fn issue_book(books: &mut Vec<Book>, id: u32) -> Result<(), String> {
    match find_book_mut(books, id) {
        Some(book) => {
            if book.status == BookStatus::Available {
                book.status = BookStatus::Issued;
                Ok(())
            } else if book.status == BookStatus::Issued {
                Err(String::from("Book is already issued."))
            } else {
                Err(String::from("Book is under maintenance."))
            }
        }
        None => Err(String::from("Book not found.")),
    }
}

fn return_book(books: &mut Vec<Book>, id: u32) -> Result<(), String> {
    match find_book_mut(books, id) {
        Some(book) => {
            if book.status == BookStatus::Issued {
                book.status = BookStatus::Available;
                Ok(())
            } else {
                Err(String::from("Book is not issued."))
            }
        }
        None => Err(String::from("Book not found.")),
    }
}

fn remove_book(books: &mut Vec<Book>, id: u32) -> Result<(), String> {
    for i in 0..books.len() {
        if books[i].id == id {
            if books[i].status == BookStatus::Issued {
                return Err(String::from("Cannot remove an issued book."));
            }

            books.remove(i);
            return Ok(());
        }
    }
    Err(String::from("Book not found."))
}

fn read_input(message: &str) -> io::Result<String> {
    print!("{}", message);
    io::stdout().flush()?;

    let mut input = String::new();
    let size = io::stdin().read_line(&mut input)?;
    if size == 0 {
        return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "Input ended."));
    }
    Ok(input.trim().to_string())
}

fn read_id() -> io::Result<Option<u32>> {
    let input = read_input("Enter Book ID: ")?;
    match input.parse::<u32>() {
        Ok(id) => Ok(Some(id)),
        Err(_) => {
            println!("Invalid Book ID. Enter a valid number.");
            Ok(None)
        }
    }
}

fn show_result(result: Result<(), String>, message: &str) {
    match result {
        Ok(()) => println!("{}", message),
        Err(error) => println!("Error: {}", error),
    }
}

fn show_menu() {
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
}

fn run() -> io::Result<()> {
    let mut books: Vec<Book> = Vec::new();

    loop {
        show_menu();
        let choice = read_input("Enter your choice: ")?;

        match choice.as_str() {
            "1" => {
                if let Some(id) = read_id()? {
                    let title = read_input("Enter title: ")?;
                    let author = read_input("Enter author name: ")?;
                    let category = read_input("Enter category: ")?;
                    let mut book = Book::new(id, title, author, category);

                    let status = read_input("Status (1. Available, 2. Maintenance) [1]: ")?;
                    match status.as_str() {
                        "" | "1" => {}
                        "2" => book.status = BookStatus::Maintenance,
                        _ => {
                            println!("Invalid status option.");
                            continue;
                        }
                    }

                    show_result(add_book(&mut books, book), "Book added successfully.");
                }
            }
            "2" => display_books(&books),
            "3" => {
                println!("1. Search by ID");
                println!("2. Search by title");
                let option = read_input("Enter search option: ")?;

                match option.as_str() {
                    "1" => {
                        if let Some(id) = read_id()? {
                            match search_book(&books, id) {
                                Some(book) => book.display(),
                                None => println!("Book not found."),
                            }
                        }
                    }
                    "2" => {
                        let title = read_input("Enter title: ")?;
                        if title.is_empty() {
                            println!("Enter a non-empty title.");
                        } else {
                            search_by_title(&books, &title);
                        }
                    }
                    _ => println!("Invalid search option."),
                }
            }
            "4" => {
                if let Some(id) = read_id()? {
                    if search_book(&books, id).is_none() {
                        println!("Book not found.");
                        continue;
                    }
                    println!("1. Update title");
                    println!("2. Update author name");
                    println!("3. Update category");
                    let option = read_input("Enter update option: ")?;
                    match option.parse::<u32>() {
                        Ok(field) if field >= 1 && field <= 3 => {
                            let value = read_input("Enter new value: ")?;
                            show_result(
                                update_book(&mut books, id, field, value),
                                "Book updated successfully.",
                            );
                        }
                        _ => println!("Invalid update option."),
                    }
                }
            }
            "5" => {
                if let Some(id) = read_id()? {
                    show_result(issue_book(&mut books, id), "Book issued successfully.");
                }
            }
            "6" => {
                if let Some(id) = read_id()? {
                    show_result(return_book(&mut books, id), "Book returned successfully.");
                }
            }
            "7" => {
                if let Some(id) = read_id()? {
                    show_result(remove_book(&mut books, id), "Book removed successfully.");
                }
            }
            "8" => {
                println!("Exiting Library Inventory System.");
                break;
            }
            _ => println!("Invalid choice. Please try again."),
        }
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        println!("Error: {}", error);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_book() -> Book {
        Book::new(
            101,
            String::from("Rust Programming"),
            String::from("Steve Klabnik"),
            String::from("Programming"),
        )
    }

    #[test]
    fn test_add_book() {
        let mut books = Vec::new();
        assert!(add_book(&mut books, sample_book()).is_ok());
        assert_eq!(books.len(), 1);
    }

    #[test]
    fn test_duplicate_id() {
        let mut books = vec![sample_book()];
        assert!(add_book(&mut books, sample_book()).is_err());
        assert_eq!(books.len(), 1);
    }

    #[test]
    fn test_empty_title() {
        let mut books = Vec::new();
        let mut book = sample_book();
        book.title = String::new();
        assert!(add_book(&mut books, book).is_err());
        assert!(books.is_empty());
    }

    #[test]
    fn test_search_existing_book() {
        let books = vec![sample_book()];
        let book = search_book(&books, 101);
        assert!(book.is_some());
        assert_eq!(book.unwrap().id, 101);
    }

    #[test]
    fn test_search_missing_book() {
        let books = vec![sample_book()];
        assert!(search_book(&books, 999).is_none());
    }

    #[test]
    fn test_issue_book() {
        let mut books = vec![sample_book()];
        assert!(issue_book(&mut books, 101).is_ok());
        assert_eq!(books[0].status, BookStatus::Issued);
    }

    #[test]
    fn test_issue_already_issued_book() {
        let mut books = vec![sample_book()];
        assert!(issue_book(&mut books, 101).is_ok());
        assert!(issue_book(&mut books, 101).is_err());
    }

    #[test]
    fn test_return_book() {
        let mut books = vec![sample_book()];
        assert!(issue_book(&mut books, 101).is_ok());
        assert!(return_book(&mut books, 101).is_ok());
        assert_eq!(books[0].status, BookStatus::Available);
    }

    #[test]
    fn test_empty_author() {
        let mut books = Vec::new();
        let mut book = sample_book();
        book.author = String::new();
        assert!(add_book(&mut books, book).is_err());
    }

    #[test]
    fn test_return_available_book() {
        let mut books = vec![sample_book()];
        assert!(return_book(&mut books, 101).is_err());
    }

    #[test]
    fn test_remove_issued_book() {
        let mut books = vec![sample_book()];
        assert!(issue_book(&mut books, 101).is_ok());
        assert!(remove_book(&mut books, 101).is_err());
        assert_eq!(books.len(), 1);
    }

    #[test]
    fn test_remove_maintenance_book() {
        let mut book = sample_book();
        book.status = BookStatus::Maintenance;
        let mut books = vec![book];
        assert!(remove_book(&mut books, 101).is_ok());
        assert!(books.is_empty());
    }

    #[test]
    fn test_update_book() {
        let mut books = vec![sample_book()];
        assert!(update_book(&mut books, 101, 1, String::from("Rust Basics")).is_ok());
        assert_eq!(books[0].title, "Rust Basics");
    }

    #[test]
    fn test_issue_maintenance_book() {
        let mut book = sample_book();
        book.status = BookStatus::Maintenance;
        let mut books = vec![book];
        assert!(issue_book(&mut books, 101).is_err());
        assert_eq!(books[0].status, BookStatus::Maintenance);
    }
}
