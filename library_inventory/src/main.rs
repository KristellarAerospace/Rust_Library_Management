
use std::io::{self, Write};

// 1. ENUM: BOOK STATUS
#[derive(Debug, Clone, Copy, PartialEq)]
enum BookStatus {
    Available,
    Issued,
    #[allow(dead_code)]
    Maintenance,
}

// 2. STRUCT: BOOK
struct Book {
    id: u32,
    title: String,
    author: String,
    category: String,
    status: BookStatus,
}

// 3. IMPLEMENTATION
impl Book {
    fn new(
        id: u32,
        title: String,
        author: String,
        category: String,
        status: BookStatus,
    ) -> Book {
        Book {
            id,
            title,
            author,
            category,
            status,
        }
    }

    fn display(&self) {
        println!(
            "ID: {} | Title: {} | Author: {} | Category: {} | Status: {:?}",
            self.id, self.title, self.author, self.category, self.status
        );
    }
}

// 4. INPUT FUNCTIONS
fn read_input(message: &str) -> io::Result<String> {
    let mut input = String::new();

    print!("{}", message);
    io::stdout().flush()?;
    io::stdin().read_line(&mut input)?;

    Ok(input.trim().to_string())
}

// FIXED: CONVERT IO ERROR INTO STRING
fn read_id() -> Result<u32, String> {
    let input = read_input("Enter Book ID: ")
        .map_err(|e| e.to_string())?;

    input
        .parse::<u32>()
        .map_err(|_| "Invalid Book ID.".to_string())
}

// 5. ADD BOOK
fn add_book(books: &mut Vec<Book>, book: Book) -> Result<(), String> {
    if book.id == 0 {
        return Err("Book ID must be greater than zero.".to_string());
    }

    if book.title.trim().is_empty() {
        return Err("Book title cannot be empty.".to_string());
    }

    if book.author.trim().is_empty() {
        return Err("Author name cannot be empty.".to_string());
    }

    if books.iter().any(|b| b.id == book.id) {
        return Err("Duplicate Book ID.".to_string());
    }

    books.push(book);
    Ok(())
}

// 6. DISPLAY ALL BOOKS
fn display_books(books: &[Book]) {
    if books.is_empty() {
        println!("No books available.");
        return;
    }

    println!("\n========== BOOK INVENTORY ==========");

    for book in books {
        book.display();
    }
}

// 7. SEARCH BOOK BY ID
fn search_by_id(books: &[Book], id: u32) -> Option<&Book> {
    books.iter().find(|book| book.id == id)
}

// 8. SEARCH BOOK BY TITLE
fn search_by_title<'a>(
    books: &'a [Book],
    title: &str,
) -> Vec<&'a Book> {
    books
        .iter()
        .filter(|b| {
            b.title.to_lowercase().contains(&title.to_lowercase())
        })
        .collect()
}

// 9. UPDATE BOOK DETAILS
fn update_book(
    books: &mut Vec<Book>,
    id: u32,
    choice: u32,
    value: String,
) -> Result<(), String> {
    if value.trim().is_empty() {
        return Err("Value cannot be empty.".to_string());
    }

    let book = books
        .iter_mut()
        .find(|b| b.id == id)
        .ok_or("Book not found.")?;

    match choice {
        1 => book.title = value,
        2 => book.author = value,
        3 => book.category = value,
        _ => return Err("Invalid update option.".to_string()),
    }

    Ok(())
}

// 10. ISSUE BOOK
fn issue_book(books: &mut Vec<Book>, id: u32) -> Result<(), String> {
    let book = books
        .iter_mut()
        .find(|b| b.id == id)
        .ok_or("Book not found.")?;

    match book.status {
        BookStatus::Available => {
            book.status = BookStatus::Issued;
            Ok(())
        }

        BookStatus::Issued => {
            Err("Book is already issued.".to_string())
        }

        BookStatus::Maintenance => {
            Err("Book is under maintenance.".to_string())
        }
    }
}

// 11. RETURN BOOK
fn return_book(books: &mut Vec<Book>, id: u32) -> Result<(), String> {
    let book = books
        .iter_mut()
        .find(|b| b.id == id)
        .ok_or("Book not found.")?;

    match book.status {
        BookStatus::Issued => {
            book.status = BookStatus::Available;
            Ok(())
        }

        BookStatus::Available => {
            Err("Book is not issued.".to_string())
        }

        BookStatus::Maintenance => {
            Err("Book is under maintenance.".to_string())
        }
    }
}

// 12. REMOVE BOOK
fn remove_book(books: &mut Vec<Book>, id: u32) -> Result<(), String> {
    let index = books
        .iter()
        .position(|b| b.id == id)
        .ok_or("Book not found.")?;

    match books[index].status {
        BookStatus::Issued => {
            Err("Cannot remove an issued book.".to_string())
        }

        BookStatus::Available | BookStatus::Maintenance => {
            let removed = books.remove(index);
            println!("Removed: {}", removed.title);
            Ok(())
        }
    }
}

// 13. MAIN FUNCTION
fn main() {
    let mut books = vec![
        Book::new(
            101,
            "Rust Programming".to_string(),
            "Steve Klabnik".to_string(),
            "Programming".to_string(),
            BookStatus::Available,
        ),

        Book::new(
            102,
            "Clean Code".to_string(),
            "Robert Martin".to_string(),
            "Software".to_string(),
            BookStatus::Issued,
        ),

        Book::new(
            103,
            "The Pragmatic Programmer".to_string(),
            "David Thomas".to_string(),
            "Technology".to_string(),
            BookStatus::Issued,
        ),

        Book::new(
            104,
            "Java Complete Reference".to_string(),
            "Herbert Schildt".to_string(),
            "Programming".to_string(),
            BookStatus::Available,
        ),

        Book::new(
            105,
            "Database Systems".to_string(),
            "Abraham Silberschatz".to_string(),
            "Database".to_string(),
            BookStatus::Available,
        ),
    ];

    loop {
        println!("\n================================");
        println!("     LIBRARY INVENTORY SYSTEM");
        println!("================================");
        println!("1. Add New Book");
        println!("2. Display All Books");
        println!("3. Search Book");
        println!("4. Update Book Details");
        println!("5. Issue Book");
        println!("6. Return Book");
        println!("7. Remove Book");
        println!("8. Exit");

        let choice = match read_input("\nEnter your choice: ") {
            Ok(v) => v,
            Err(e) => {
                println!("Input error: {}", e);
                continue;
            }
        };

        match choice.as_str() {

            // ADD BOOK
            "1" => {
                let id = match read_id() {
                    Ok(v) => v,
                    Err(e) => {
                        println!("{}", e);
                        continue;
                    }
                };

                let title = match read_input("Enter Title: ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("{}", e);
                        continue;
                    }
                };

                let author = match read_input("Enter Author: ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("{}", e);
                        continue;
                    }
                };

                let category = match read_input("Enter Category: ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("{}", e);
                        continue;
                    }
                };

                let book = Book::new(
                    id,
                    title,
                    author,
                    category,
                    BookStatus::Available,
                );

                match add_book(&mut books, book) {
                    Ok(()) => println!("Book added successfully!"),
                    Err(e) => println!("Error: {}", e),
                }
            }

            // DISPLAY BOOKS
            "2" => {
                display_books(&books);
            }

            // SEARCH BOOK
            "3" => {
                println!("1. Search by ID");
                println!("2. Search by Title");

                let option = match read_input("Enter choice: ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("{}", e);
                        continue;
                    }
                };

                match option.as_str() {
                    "1" => {
                        let id = match read_id() {
                            Ok(v) => v,
                            Err(e) => {
                                println!("{}", e);
                                continue;
                            }
                        };

                        match search_by_id(&books, id) {
                            Some(book) => book.display(),
                            None => println!("Book not found."),
                        }
                    }

                    "2" => {
                        let title = match read_input("Enter Title: ") {
                            Ok(v) => v,
                            Err(e) => {
                                println!("{}", e);
                                continue;
                            }
                        };

                        let results = search_by_title(&books, &title);

                        if results.is_empty() {
                            println!("No matching books found.");
                        } else {
                            for book in results {
                                book.display();
                            }
                        }
                    }

                    _ => println!("Invalid search option."),
                }
            }

            // UPDATE BOOK
            "4" => {
                let id = match read_id() {
                    Ok(v) => v,
                    Err(e) => {
                        println!("{}", e);
                        continue;
                    }
                };

                println!("1. Update Title");
                println!("2. Update Author");
                println!("3. Update Category");

                let option = match read_input("Enter option: ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("{}", e);
                        continue;
                    }
                };

                let option = match option.parse::<u32>() {
                    Ok(v) => v,
                    Err(_) => {
                        println!("Invalid option.");
                        continue;
                    }
                };

                let value = match read_input("Enter new value: ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("{}", e);
                        continue;
                    }
                };

                match update_book(&mut books, id, option, value) {
                    Ok(()) => println!("Book updated successfully!"),
                    Err(e) => println!("Error: {}", e),
                }
            }

            // ISSUE BOOK
            "5" => {
                let id = match read_id() {
                    Ok(v) => v,
                    Err(e) => {
                        println!("{}", e);
                        continue;
                    }
                };

                match issue_book(&mut books, id) {
                    Ok(()) => println!("Book issued successfully!"),
                    Err(e) => println!("Error: {}", e),
                }
            }

            // RETURN BOOK
            "6" => {
                let id = match read_id() {
                    Ok(v) => v,
                    Err(e) => {
                        println!("{}", e);
                        continue;
                    }
                };

                match return_book(&mut books, id) {
                    Ok(()) => println!("Book returned successfully!"),
                    Err(e) => println!("Error: {}", e),
                }
            }

            // REMOVE BOOK
            "7" => {
                let id = match read_id() {
                    Ok(v) => v,
                    Err(e) => {
                        println!("{}", e);
                        continue;
                    }
                };

                match remove_book(&mut books, id) {
                    Ok(()) => println!("Book removed successfully!"),
                    Err(e) => println!("Error: {}", e),
                }
            }

            // EXIT
            "8" => {
                println!("Exiting Library Inventory System.");
                break;
            }

            // INVALID OPTION
            _ => {
                println!("Invalid menu selection. Try again.");
            }
        }
    }
}

// 14. UNIT TESTS
#[cfg(test)]
mod tests {
    use super::*;

    fn sample_book() -> Book {
        Book::new(
            101,
            "Rust Programming".to_string(),
            "Steve Klabnik".to_string(),
            "Programming".to_string(),
            BookStatus::Available,
        )
    }

    #[test]
    fn test_add_book() {
        let mut books = Vec::new();

        assert!(add_book(&mut books, sample_book()).is_ok());
        assert_eq!(books.len(), 1);
    }

    #[test]
    fn test_duplicate_book_id() {
        let mut books = vec![sample_book()];

        assert!(add_book(&mut books, sample_book()).is_err());
    }

    #[test]
    fn test_empty_title() {
        let mut books = Vec::new();

        let book = Book::new(
            102,
            "".to_string(),
            "Author".to_string(),
            "Programming".to_string(),
            BookStatus::Available,
        );

        assert!(add_book(&mut books, book).is_err());
    }

    #[test]
    fn test_search_existing_book() {
        let books = vec![sample_book()];

        assert!(search_by_id(&books, 101).is_some());
    }

    #[test]
    fn test_search_non_existing_book() {
        let books = vec![sample_book()];

        assert!(search_by_id(&books, 999).is_none());
    }

    #[test]
    fn test_issue_book() {
        let mut books = vec![sample_book()];

        assert!(issue_book(&mut books, 101).is_ok());

        assert_eq!(
            search_by_id(&books, 101).unwrap().status,
            BookStatus::Issued
        );
    }

    #[test]
    fn test_issue_already_issued_book() {
        let mut books = vec![sample_book()];

        issue_book(&mut books, 101).unwrap();

        assert!(issue_book(&mut books, 101).is_err());
    }

    #[test]
    fn test_return_issued_book() {
        let mut books = vec![sample_book()];

        issue_book(&mut books, 101).unwrap();

        assert!(return_book(&mut books, 101).is_ok());

        assert_eq!(
            search_by_id(&books, 101).unwrap().status,
            BookStatus::Available
        );
    }
}
