use std::io::{self, Write};

// ==========================================
// QUESTION 1: ENUM - BOOK STATUS
// ==========================================

#[derive(Debug, Clone, PartialEq)]
enum BookStatus {
    Available,
    Issued,
    Maintenance,
}

// ==========================================
// QUESTION 1: STRUCT - BOOK
// ==========================================

#[derive(Debug, Clone)]
struct Book {
    id: u32,
    title: String,
    author: String,
    category: String,
    status: BookStatus,
}

// ==========================================
// BOOK IMPLEMENTATION
// ==========================================

impl Book {
    fn new(id: u32, title: String, author: String, category: String) -> Result<Book, String> {
        if title.trim().is_empty() {
            return Err("Book title cannot be empty!".to_string());
        }

        if author.trim().is_empty() {
            return Err("Author name cannot be empty!".to_string());
        }

        Ok(Book {
            id,
            title,
            author,
            category,
            status: BookStatus::Available,
        })
    }

    // Display book details
    fn display(&self) {
        println!("------------------------------------");
        println!("Book ID   : {}", self.id);
        println!("Title     : {}", self.title);
        println!("Author    : {}", self.author);
        println!("Category  : {}", self.category);
        println!("Status    : {:?}", self.status);
        println!("------------------------------------");
    }
}

// ==========================================
// LIBRARY STRUCT
// ==========================================

struct Library {
    books: Vec<Book>,
}

// ==========================================
// LIBRARY IMPLEMENTATION
// ==========================================

impl Library {
    // Create an empty library
    fn new() -> Library {
        Library { books: Vec::new() }
    }

    // ======================================
    // QUESTION 2: ADD BOOK
    // ======================================

    fn add_book(&mut self, book: Book) -> Result<(), String> {
        // Check duplicate ID
        if self.books.iter().any(|b| b.id == book.id) {
            return Err("Duplicate Book ID! Book already exists.".to_string());
        }

        self.books.push(book);

        Ok(())
    }

    // ======================================
    // QUESTION 2: DISPLAY ALL BOOKS
    // ======================================

    fn display_all(&self) {
        if self.books.is_empty() {
            println!("No books available in the library.");
            return;
        }

        println!("\n========== ALL BOOK RECORDS ==========");

        for book in &self.books {
            book.display();
        }
    }

    // ======================================
    // QUESTION 3: SEARCH BOOK BY ID
    // ======================================

    fn search_by_id(&self, id: u32) -> Option<&Book> {
        self.books.iter().find(|book| book.id == id)
    }

    // ======================================
    // QUESTION 3: SEARCH BOOK BY TITLE
    // ======================================

    fn search_by_title(&self, title: &str) -> Vec<&Book> {
        self.books
            .iter()
            .filter(|book| book.title.to_lowercase().contains(&title.to_lowercase()))
            .collect()
    }

    // ======================================
    // QUESTION 3: UPDATE BOOK
    // ======================================

    fn update_book(
        &mut self,
        id: u32,
        new_title: Option<String>,
        new_author: Option<String>,
        new_category: Option<String>,
    ) -> Result<(), String> {
        // Validate title
        if let Some(ref title) = new_title {
            if title.trim().is_empty() {
                return Err("Book title cannot be empty!".to_string());
            }
        }

        // Validate author
        if let Some(ref author) = new_author {
            if author.trim().is_empty() {
                return Err("Author name cannot be empty!".to_string());
            }
        }

        let book = self
            .books
            .iter_mut()
            .find(|book| book.id == id)
            .ok_or("Book not found!".to_string())?;

        if let Some(title) = new_title {
            book.title = title;
        }

        if let Some(author) = new_author {
            book.author = author;
        }

        if let Some(category) = new_category {
            book.category = category;
        }

        Ok(())
    }

    // ======================================
    // QUESTION 4: ISSUE BOOK
    // ======================================

    fn issue_book(&mut self, id: u32) -> Result<(), String> {
        let book = self
            .books
            .iter_mut()
            .find(|book| book.id == id)
            .ok_or("Book not found!".to_string())?;

        match book.status {
            BookStatus::Available => {
                book.status = BookStatus::Issued;
                Ok(())
            }

            BookStatus::Issued => Err("Book is already issued!".to_string()),

            BookStatus::Maintenance => Err("Book is under maintenance!".to_string()),
        }
    }

    // ======================================
    // QUESTION 4: RETURN BOOK
    // ======================================

    fn return_book(&mut self, id: u32) -> Result<(), String> {
        let book = self
            .books
            .iter_mut()
            .find(|book| book.id == id)
            .ok_or("Book not found!".to_string())?;

        match book.status {
            BookStatus::Issued => {
                book.status = BookStatus::Available;
                Ok(())
            }

            BookStatus::Available => Err("Book is not issued!".to_string()),

            BookStatus::Maintenance => Err("Book is under maintenance!".to_string()),
        }
    }

    // ======================================
    // NEW: MARK BOOK UNDER MAINTENANCE
    // ======================================

    fn set_maintenance(&mut self, id: u32) -> Result<(), String> {
        let book = self
            .books
            .iter_mut()
            .find(|book| book.id == id)
            .ok_or("Book not found!".to_string())?;

        match book.status {
            BookStatus::Available => {
                book.status = BookStatus::Maintenance;
                Ok(())
            }

            BookStatus::Issued => Err("Cannot mark an issued book for maintenance!".to_string()),

            BookStatus::Maintenance => Err("Book is already under maintenance!".to_string()),
        }
    }

    // ======================================
    // QUESTION 5: REMOVE BOOK
    // ======================================

    fn remove_book(&mut self, id: u32) -> Result<(), String> {
        let position = self
            .books
            .iter()
            .position(|book| book.id == id)
            .ok_or("Book not found!".to_string())?;

        if self.books[position].status == BookStatus::Issued {
            return Err("Cannot remove an issued book!".to_string());
        }

        self.books.remove(position);

        Ok(())
    }
}

// ==========================================
// INPUT FUNCTIONS
// ==========================================

// Read user input
fn read_input(message: &str) -> String {
    print!("{}", message);

    if let Err(error) = io::stdout().flush() {
        eprintln!("Output error: {}", error);
    }

    let mut input = String::new();

    match io::stdin().read_line(&mut input) {
        Ok(_) => input.trim().to_string(),

        Err(_) => {
            println!("Unable to read input!");
            String::new()
        }
    }
}

// Read Book ID
fn read_book_id() -> Option<u32> {
    let input = read_input("Enter Book ID: ");

    match input.parse::<u32>() {
        Ok(id) => Some(id),

        Err(_) => {
            println!("Invalid Book ID! Enter a valid number.");
            None
        }
    }
}

// Display operation result
fn show_result(result: Result<(), String>) {
    match result {
        Ok(()) => println!("Operation completed successfully!"),

        Err(error) => println!("Error: {}", error),
    }
}

// ==========================================
// MAIN FUNCTION
// ==========================================

fn main() {
    let mut library = Library::new();

    loop {
        println!("\n========================================");
        println!("       LIBRARY INVENTORY SYSTEM");
        println!("========================================");

        println!("1. Add New Book");
        println!("2. Display All Books");
        println!("3. Search Book");
        println!("4. Update Book Details");
        println!("5. Issue Book");
        println!("6. Return Book");
        println!("7. Remove Book");
        println!("8. Exit");
        println!("9. Mark Book Under Maintenance");

        println!("========================================");

        let choice = read_input("Enter your choice: ");

        match choice.as_str() {
            // ==================================
            // 1. ADD NEW BOOK
            // ==================================
            "1" => {
                let id = match read_book_id() {
                    Some(id) => id,
                    None => continue,
                };

                let title = read_input("Enter Book Title: ");
                let author = read_input("Enter Author Name: ");
                let category = read_input("Enter Category: ");

                let book = Book::new(id, title, author, category);

                match book {
                    Ok(book) => {
                        show_result(library.add_book(book));
                    }

                    Err(error) => {
                        println!("Error: {}", error);
                    }
                }
            }

            // ==================================
            // 2. DISPLAY ALL BOOKS
            // ==================================
            "2" => {
                library.display_all();
            }

            // ==================================
            // 3. SEARCH BOOK
            // ==================================
            "3" => {
                println!("1. Search by Book ID");
                println!("2. Search by Book Title");

                let search_choice = read_input("Enter search choice: ");

                match search_choice.as_str() {
                    "1" => {
                        let id = match read_book_id() {
                            Some(id) => id,
                            None => continue,
                        };

                        match library.search_by_id(id) {
                            Some(book) => book.display(),

                            None => println!("Book not found!"),
                        }
                    }

                    "2" => {
                        let title = read_input("Enter Book Title: ");

                        let results = library.search_by_title(&title);

                        if results.is_empty() {
                            println!("No matching books found!");
                        } else {
                            for book in results {
                                book.display();
                            }
                        }
                    }

                    _ => println!("Invalid search selection!"),
                }
            }

            // ==================================
            // 4. UPDATE BOOK
            // ==================================
            "4" => {
                let id = match read_book_id() {
                    Some(id) => id,
                    None => continue,
                };

                if library.search_by_id(id).is_none() {
                    println!("Book not found!");
                    continue;
                }

                println!("Leave a field empty to keep its current value.");

                let title = read_input("Enter New Title: ");
                let author = read_input("Enter New Author: ");
                let category = read_input("Enter New Category: ");

                let result = library.update_book(
                    id,
                    if title.is_empty() { None } else { Some(title) },
                    if author.is_empty() {
                        None
                    } else {
                        Some(author)
                    },
                    if category.is_empty() {
                        None
                    } else {
                        Some(category)
                    },
                );

                show_result(result);
            }

            // ==================================
            // 5. ISSUE BOOK
            // ==================================
            "5" => {
                let id = match read_book_id() {
                    Some(id) => id,
                    None => continue,
                };

                show_result(library.issue_book(id));
            }

            // ==================================
            // 6. RETURN BOOK
            // ==================================
            "6" => {
                let id = match read_book_id() {
                    Some(id) => id,
                    None => continue,
                };

                show_result(library.return_book(id));
            }

            // ==================================
            // 7. REMOVE BOOK
            // ==================================
            "7" => {
                let id = match read_book_id() {
                    Some(id) => id,
                    None => continue,
                };

                show_result(library.remove_book(id));
            }

            // ==================================
            // 8. EXIT
            // ==================================
            "8" => {
                println!("Thank you for using Library Inventory System!");
                break;
            }

            // ==================================
            // 9. MAINTENANCE
            // ==================================
            "9" => {
                let id = match read_book_id() {
                    Some(id) => id,
                    None => continue,
                };

                show_result(library.set_maintenance(id));
            }

            // ==================================
            // INVALID MENU SELECTION
            // ==================================
            _ => {
                println!("Invalid menu selection! Please select 1-9.");
            }
        }
    }
}

// ==========================================
// QUESTION 8: UNIT TESTING
// ==========================================

#[cfg(test)]
mod tests {

    use super::*;

    // Helper function
    fn sample_book() -> Book {
        Book::new(
            101,
            "Rust Programming".to_string(),
            "Steve Klabnik".to_string(),
            "Programming".to_string(),
        )
        .unwrap()
    }

    // TEST 1: Add book
    #[test]
    fn test_add_book() {
        let mut library = Library::new();

        let result = library.add_book(sample_book());

        assert!(result.is_ok());
        assert_eq!(library.books.len(), 1);
    }

    // TEST 2: Duplicate Book ID
    #[test]
    fn test_duplicate_book() {
        let mut library = Library::new();

        library.add_book(sample_book()).unwrap();

        let result = library.add_book(sample_book());

        assert!(result.is_err());
    }

    // TEST 3: Empty title
    #[test]
    fn test_empty_title() {
        let result = Book::new(
            102,
            "".to_string(),
            "Robert Martin".to_string(),
            "Software".to_string(),
        );

        assert!(result.is_err());
    }

    // TEST 4: Empty author
    #[test]
    fn test_empty_author() {
        let result = Book::new(
            103,
            "Clean Code".to_string(),
            "".to_string(),
            "Software".to_string(),
        );

        assert!(result.is_err());
    }

    // TEST 5: Search existing book
    #[test]
    fn test_search_existing_book() {
        let mut library = Library::new();

        library.add_book(sample_book()).unwrap();

        let result = library.search_by_id(101);

        assert!(result.is_some());
        assert_eq!(result.unwrap().title, "Rust Programming");
    }

    // TEST 6: Search non-existing book
    #[test]
    fn test_search_non_existing_book() {
        let library = Library::new();

        let result = library.search_by_id(999);

        assert!(result.is_none());
    }

    // TEST 7: Successfully issue book
    #[test]
    fn test_issue_book() {
        let mut library = Library::new();

        library.add_book(sample_book()).unwrap();

        let result = library.issue_book(101);

        assert!(result.is_ok());

        assert_eq!(
            library.search_by_id(101).unwrap().status,
            BookStatus::Issued
        );
    }

    // TEST 8: Prevent issuing already-issued book
    #[test]
    fn test_issue_already_issued_book() {
        let mut library = Library::new();

        library.add_book(sample_book()).unwrap();

        library.issue_book(101).unwrap();

        let result = library.issue_book(101);

        assert!(result.is_err());
    }

    // TEST 9: Successfully return book
    #[test]
    fn test_return_book() {
        let mut library = Library::new();

        library.add_book(sample_book()).unwrap();

        library.issue_book(101).unwrap();

        let result = library.return_book(101);

        assert!(result.is_ok());

        assert_eq!(
            library.search_by_id(101).unwrap().status,
            BookStatus::Available
        );
    }

    // TEST 10: Prevent removing issued book
    #[test]
    fn test_remove_issued_book() {
        let mut library = Library::new();

        library.add_book(sample_book()).unwrap();

        library.issue_book(101).unwrap();

        let result = library.remove_book(101);

        assert!(result.is_err());
    }

    // TEST 11: Remove available book
    #[test]
    fn test_remove_available_book() {
        let mut library = Library::new();

        library.add_book(sample_book()).unwrap();

        let result = library.remove_book(101);

        assert!(result.is_ok());
        assert_eq!(library.books.len(), 0);
    }

    // TEST 12: Update book
    #[test]
    fn test_update_book() {
        let mut library = Library::new();

        library.add_book(sample_book()).unwrap();

        let result = library.update_book(101, Some("Advanced Rust".to_string()), None, None);

        assert!(result.is_ok());

        assert_eq!(library.search_by_id(101).unwrap().title, "Advanced Rust");
    }

    // TEST 13: Return a book that is not issued
    #[test]
    fn test_return_available_book() {
        let mut library = Library::new();

        library.add_book(sample_book()).unwrap();

        let result = library.return_book(101);

        assert!(result.is_err());
    }

    // TEST 14: Remove non-existing book
    #[test]
    fn test_remove_non_existing_book() {
        let mut library = Library::new();

        let result = library.remove_book(999);

        assert!(result.is_err());
    }

    // TEST 15: Mark book under maintenance
    #[test]
    fn test_set_maintenance() {
        let mut library = Library::new();

        library.add_book(sample_book()).unwrap();

        let result = library.set_maintenance(101);

        assert!(result.is_ok());

        assert_eq!(
            library.search_by_id(101).unwrap().status,
            BookStatus::Maintenance
        );
    }
}
