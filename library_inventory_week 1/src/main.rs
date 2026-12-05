use std::io::{self, Write};

#[derive(Debug, Clone, PartialEq, Eq)]
enum BookStatus {
    Available,
    Issued,
    Maintenance,
}

#[derive(Debug, Clone)]
struct Book {
    id: u32,
    title: String,
    author: String,
    category: String,
    status: BookStatus,
}

impl Book {
    fn new(id: u32, title: String, author: String, category: String) -> Book {
        Book {
            id,
            title,
            author,
            category,
            status: BookStatus::Available,
        }
    }

    fn display(&self) {
        println!("ID: {}", self.id);
        println!("Title: {}", self.title);
        println!("Author: {}", self.author);
        println!("Category: {}", self.category);
        println!("Status: {:?}\n", self.status);
    }
}

// answer 6
struct Library {
    books: Vec<Book>,
}

impl Library {
    fn new() -> Library {
        Library { books: Vec::new() }
    }

    // answer 2
    fn add_book(&mut self, book: Book) -> Result<(), String> {
        if book.title.trim().is_empty() {
            return Err("Book title cannot be empty.".to_string());
        }

        if book.author.trim().is_empty() {
            return Err("Author name cannot be empty.".to_string());
        }

        if self.books.iter().any(|b| b.id == book.id) {
            return Err("A book with this ID already exists.".to_string());
        }

        self.books.push(book);
        Ok(())
    }

    // answer 3
    fn find_by_id(&self, id: u32) -> Option<&Book> {
        self.books.iter().find(|book| book.id == id)
    }

    // answer 3
    fn find_by_title(&self, title: &str) -> Vec<&Book> {
        self.books
            .iter()
            .filter(|book| book.title.to_lowercase().contains(&title.to_lowercase()))
            .collect()
    }

    // answer 2
    fn display_all(&self) {
        if self.books.is_empty() {
            println!("There are no books in the library.");
            return;
        }

        for book in &self.books {
            book.display();
        }
    }

    // answer 3
    fn update_book(
        &mut self,
        id: u32,
        title: Option<String>,
        author: Option<String>,
        category: Option<String>,
    ) -> Result<(), String> {
        if let Some(ref value) = title {
            if value.trim().is_empty() {
                return Err("Book title cannot be empty.".to_string());
            }
        }
        if let Some(ref value) = author {
            if value.trim().is_empty() {
                return Err("Author name cannot be empty.".to_string());
            }
        }

        let book = self.books.iter_mut().find(|book| book.id == id);

        match book {
            Some(book) => {
                if let Some(value) = title {
                    book.title = value;
                }
                if let Some(value) = author {
                    book.author = value;
                }
                if let Some(value) = category {
                    book.category = value;
                }
                Ok(())
            }
            None => Err("Book not found.".to_string()),
        }
    }

    // answer 4
    fn issue_book(&mut self, id: u32) -> Result<(), String> {
        match self.books.iter_mut().find(|book| book.id == id) {
            Some(book) => {
                if book.status == BookStatus::Available {
                    book.status = BookStatus::Issued;
                    Ok(())
                } else {
                    Err("This book is not available to issue.".to_string())
                }
            }
            None => Err("Book not found.".to_string()),
        }
    }

    // answer 4
    fn return_book(&mut self, id: u32) -> Result<(), String> {
        match self.books.iter_mut().find(|book| book.id == id) {
            Some(book) => {
                if book.status == BookStatus::Issued {
                    book.status = BookStatus::Available;
                    Ok(())
                } else {
                    Err("This book has not been issued.".to_string())
                }
            }
            None => Err("Book not found.".to_string()),
        }
    }

    // answer 5
    fn remove_book(&mut self, id: u32) -> Result<Book, String> {
        let position = self.books.iter().position(|book| book.id == id);

        match position {
            Some(index) => {
                if self.books[index].status == BookStatus::Issued {
                    return Err("An issued book cannot be removed.".to_string());
                }

                let removed_book = self.books.remove(index);
                Ok(removed_book)
            }
            None => Err("Book not found.".to_string()),
        }
    }
}

fn get_input(message: &str) -> String {
    print!("{}", message);
    let _ = io::stdout().flush();

    let mut input = String::new();
    let _ = io::stdin().read_line(&mut input);
    input.trim().to_string()
}

// answer 7
fn get_book_id() -> Result<u32, String> {
    let input = get_input("Enter Book ID: ");
    input
        .parse::<u32>()
        .map_err(|_| "Invalid Book ID. Please enter a whole number.".to_string())
}

fn show_menu() {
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
}

fn main() {
    let mut library = Library::new();

    let book1 = Book::new(
        101,
        "Rust Programming".to_string(),
        "Steve Klabnik".to_string(),
        "Programming".to_string(),
    );
    let mut book2 = Book::new(
        102,
        "Clean Code".to_string(),
        "Robert Martin".to_string(),
        "Software".to_string(),
    );
    let mut book3 = Book::new(
        103,
        "The Pragmatic Programmer".to_string(),
        "David Thomas".to_string(),
        "Technology".to_string(),
    );
    let book4 = Book::new(
        104,
        "Java Complete Reference".to_string(),
        "Herbert Schildt".to_string(),
        "Programming".to_string(),
    );
    let book5 = Book::new(
        105,
        "Database Systems".to_string(),
        "Abraham Silberschatz".to_string(),
        "Database".to_string(),
    );

    book2.status = BookStatus::Issued;
    book3.status = BookStatus::Issued;

    let _ = library.add_book(book1);
    let _ = library.add_book(book2);
    let _ = library.add_book(book3);
    let _ = library.add_book(book4);
    let _ = library.add_book(book5);

    loop {
        show_menu();
        let choice = get_input("Enter your choice: ");

        match choice.as_str() {
            "1" => {
                println!("\nADD A NEW BOOK");
                match get_book_id() {
                    Ok(id) => {
                        let title = get_input("Enter title: ");
                        let author = get_input("Enter author: ");
                        let category = get_input("Enter category: ");
                        let book = Book::new(id, title, author, category);

                        match library.add_book(book) {
                            Ok(()) => println!("Book added successfully!"),
                            Err(error) => println!("Error: {}", error),
                        }
                    }
                    Err(error) => println!("Error: {}", error),
                }
            }
            "2" => {
                println!("\nALL BOOKS");
                library.display_all();
            }
            "3" => {
                println!("\nSEARCH BOOK");
                println!("1. Search by ID");
                println!("2. Search by title");
                let search_choice = get_input("Choose search type: ");

                match search_choice.as_str() {
                    "1" => match get_book_id() {
                        Ok(id) => match library.find_by_id(id) {
                            Some(book) => book.display(),
                            None => println!("Book not found."),
                        },
                        Err(error) => println!("Error: {}", error),
                    },
                    "2" => {
                        let title = get_input("Enter title or part of title: ");
                        let results = library.find_by_title(&title);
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
            "4" => {
                println!("\nUPDATE BOOK DETAILS");
                match get_book_id() {
                    Ok(id) => {
                        if library.find_by_id(id).is_none() {
                            println!("Book not found.");
                            continue;
                        }

                        println!("Leave a field blank to keep its current value.");
                        let title = get_input("New title: ");
                        let author = get_input("New author: ");
                        let category = get_input("New category: ");

                        let title = if title.is_empty() { None } else { Some(title) };
                        let author = if author.is_empty() {
                            None
                        } else {
                            Some(author)
                        };
                        let category = if category.is_empty() {
                            None
                        } else {
                            Some(category)
                        };

                        match library.update_book(id, title, author, category) {
                            Ok(()) => println!("Book updated successfully!"),
                            Err(error) => println!("Error: {}", error),
                        }
                    }
                    Err(error) => println!("Error: {}", error),
                }
            }
            "5" => match get_book_id() {
                Ok(id) => match library.issue_book(id) {
                    Ok(()) => println!("Book issued successfully!"),
                    Err(error) => println!("Error: {}", error),
                },
                Err(error) => println!("Error: {}", error),
            },
            "6" => match get_book_id() {
                Ok(id) => match library.return_book(id) {
                    Ok(()) => println!("Book returned successfully!"),
                    Err(error) => println!("Error: {}", error),
                },
                Err(error) => println!("Error: {}", error),
            },
            "7" => match get_book_id() {
                Ok(id) => match library.remove_book(id) {
                    Ok(book) => println!("Removed book: {}", book.title),
                    Err(error) => println!("Error: {}", error),
                },
                Err(error) => println!("Error: {}", error),
            },
            "8" => {
                println!("Thank you for using the Library Inventory System!");
                break;
            }
            _ => println!("Invalid menu selection. Please choose 1 to 8."),
        }
    }
}

// answer 8
#[cfg(test)]
mod tests {
    use super::*;

    fn make_library_with_one_book() -> Library {
        let mut library = Library::new();
        let book = Book::new(
            1,
            "Rust Basics".to_string(),
            "John Smith".to_string(),
            "Programming".to_string(),
        );
        library.add_book(book).unwrap();
        library
    }

    #[test]
    fn test_successfully_add_book() {
        let mut library = Library::new();
        let book = Book::new(1, "Rust".to_string(), "Steve".to_string(), "IT".to_string());
        assert!(library.add_book(book).is_ok());
        assert_eq!(library.books.len(), 1);
    }

    #[test]
    fn test_duplicate_book_id() {
        let mut library = make_library_with_one_book();
        let book = Book::new(
            1,
            "Another Book".to_string(),
            "Author".to_string(),
            "IT".to_string(),
        );
        assert!(library.add_book(book).is_err());
    }

    #[test]
    fn test_empty_title_is_rejected() {
        let mut library = Library::new();
        let book = Book::new(2, "   ".to_string(), "Author".to_string(), "IT".to_string());
        assert!(library.add_book(book).is_err());
    }

    #[test]
    fn test_search_existing_book() {
        let library = make_library_with_one_book();
        assert!(library.find_by_id(1).is_some());
    }

    #[test]
    fn test_search_missing_book() {
        let library = make_library_with_one_book();
        assert!(library.find_by_id(99).is_none());
    }

    #[test]
    fn test_successfully_issue_book() {
        let mut library = make_library_with_one_book();
        assert!(library.issue_book(1).is_ok());
        assert_eq!(library.find_by_id(1).unwrap().status, BookStatus::Issued);
    }

    #[test]
    fn test_cannot_issue_already_issued_book() {
        let mut library = make_library_with_one_book();
        library.issue_book(1).unwrap();
        assert!(library.issue_book(1).is_err());
    }

    #[test]
    fn test_successfully_return_issued_book() {
        let mut library = make_library_with_one_book();
        library.issue_book(1).unwrap();
        assert!(library.return_book(1).is_ok());
        assert_eq!(library.find_by_id(1).unwrap().status, BookStatus::Available);
    }

    #[test]
    fn test_cannot_remove_issued_book() {
        let mut library = make_library_with_one_book();
        library.issue_book(1).unwrap();
        assert!(library.remove_book(1).is_err());
    }
}
