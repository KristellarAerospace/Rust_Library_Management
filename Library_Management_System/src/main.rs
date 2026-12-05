use std::io::{self, Write};

#[derive(Debug, Clone, PartialEq)]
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
    fn new(id: u32, title: String, author: String, category: String) -> Result<Book, String> {
        if title.trim().is_empty() {
            return Err("Book title cannot be empty.".to_string());
        }
        if author.trim().is_empty() {
            return Err("Author name cannot be empty.".to_string());
        }

        Ok(Book {
            id,
            title,
            author,
            category,
            status: BookStatus::Available,
        })
    }
}

#[derive(Debug, Default)]
struct Library {
    books: Vec<Book>,
}

impl Library {
    fn add_book(&mut self, book: Book) -> Result<(), String> {
        if self.books.iter().any(|b| b.id == book.id) {
            return Err("A book with this ID already exists.".to_string());
        }
        self.books.push(book);
        Ok(())
    }

    fn display_books(&self) {
        if self.books.is_empty() {
            println!("No books in the library.");
            return;
        }

        for book in &self.books {
            println!(
                "ID: {}, Title: {}, Author: {}, Category: {}, Status: {:?}",
                book.id, book.title, book.author, book.category, book.status
            );
        }
    }

    fn search_by_id(&self, id: u32) -> Option<&Book> {
        self.books.iter().find(|book| book.id == id)
    }

    fn search_by_title(&self, title: &str) -> Vec<&Book> {
        self.books
            .iter()
            .filter(|book| book.title.to_lowercase().contains(&title.to_lowercase()))
            .collect()
    }

    fn update_title(&mut self, id: u32, new_title: String) -> Result<(), String> {
        if new_title.trim().is_empty() {
            return Err("Book title cannot be empty.".to_string());
        }
        match self.books.iter_mut().find(|book| book.id == id) {
            Some(book) => {
                book.title = new_title;
                Ok(())
            }
            None => Err("Book not found.".to_string()),
        }
    }

    fn update_author(&mut self, id: u32, new_author: String) -> Result<(), String> {
        if new_author.trim().is_empty() {
            return Err("Author name cannot be empty.".to_string());
        }
        match self.books.iter_mut().find(|book| book.id == id) {
            Some(book) => {
                book.author = new_author;
                Ok(())
            }
            None => Err("Book not found.".to_string()),
        }
    }

    fn update_category(&mut self, id: u32, new_category: String) -> Result<(), String> {
        match self.books.iter_mut().find(|book| book.id == id) {
            Some(book) => {
                book.category = new_category;
                Ok(())
            }
            None => Err("Book not found.".to_string()),
        }
    }

    fn issue_book(&mut self, id: u32) -> Result<(), String> {
        match self.books.iter_mut().find(|book| book.id == id) {
            Some(book) if book.status == BookStatus::Available => {
                book.status = BookStatus::Issued;
                Ok(())
            }
            Some(_) => Err("Book is not available to issue.".to_string()),
            None => Err("Book not found.".to_string()),
        }
    }

    fn return_book(&mut self, id: u32) -> Result<(), String> {
        match self.books.iter_mut().find(|book| book.id == id) {
            Some(book) if book.status == BookStatus::Issued => {
                book.status = BookStatus::Available;
                Ok(())
            }
            Some(_) => Err("This book is not currently issued.".to_string()),
            None => Err("Book not found.".to_string()),
        }
    }

    fn remove_book(&mut self, id: u32) -> Result<(), String> {
        match self.books.iter().position(|book| book.id == id) {
            Some(index)
                if self.books[index].status == BookStatus::Available
                    || self.books[index].status == BookStatus::Maintenance =>
            {
                self.books.remove(index);
                Ok(())
            }
            Some(_) => Err("An issued book cannot be removed.".to_string()),
            None => Err("Book not found.".to_string()),
        }
    }
}

fn read_line(prompt: &str) -> String {
    print!("{prompt}");
    let _ = io::stdout().flush();

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Could not read input");
    input.trim().to_string()
}

fn read_id() -> Option<u32> {
    read_line("Enter Book ID: ").parse::<u32>().ok()
}

fn main() {
    let mut library = Library::default();

    // A few sample books to make the application easy to test.
    let sample_books = [
        (101, "Rust Programming", "Steve Klabnik", "Programming"),
        (102, "Clean Code", "Robert Martin", "Software"),
        (103, "The Pragmatic Programmer", "David Thomas", "Technology"),
        (104, "Java Complete Reference", "Herbert Schildt", "Programming"),
        (105, "Database Systems", "Abraham Silberschatz", "Database"),
    ];

    for (id, title, author, category) in sample_books {
        let book = Book::new(
            id,
            title.to_string(),
            author.to_string(),
            category.to_string(),
        )
        .expect("Sample book data should be valid");
        let _ = library.add_book(book);
    }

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

        match read_line("Enter your choice: ").as_str() {
            "1" => {
                let id = match read_id() {
                    Some(id) => id,
                    None => {
                        println!("Invalid Book ID. Please enter a number.");
                        continue;
                    }
                };
                let title = read_line("Enter title: ");
                let author = read_line("Enter author: ");
                let category = read_line("Enter category: ");

                match Book::new(id, title, author, category)
                    .and_then(|book| library.add_book(book))
                {
                    Ok(()) => println!("Book added successfully."),
                    Err(error) => println!("Error: {error}"),
                }
            }
            "2" => library.display_books(),
            "3" => {
                println!("1. Search by ID");
                println!("2. Search by title");
                match read_line("Choose search type: ").as_str() {
                    "1" => match read_id() {
                        Some(id) => match library.search_by_id(id) {
                            Some(book) => println!("{book:?}"),
                            None => println!("Book not found."),
                        },
                        None => println!("Invalid Book ID."),
                    },
                    "2" => {
                        let title = read_line("Enter title or part of title: ");
                        let found = library.search_by_title(&title);
                        if found.is_empty() {
                            println!("Book not found.");
                        } else {
                            for book in found {
                                println!("{book:?}");
                            }
                        }
                    }
                    _ => println!("Invalid search option."),
                }
            }
            "4" => {
                let id = match read_id() {
                    Some(id) => id,
                    None => {
                        println!("Invalid Book ID.");
                        continue;
                    }
                };
                println!("1. Update title");
                println!("2. Update author");
                println!("3. Update category");
                let result = match read_line("Choose field: ").as_str() {
                    "1" => library.update_title(id, read_line("Enter new title: ")),
                    "2" => library.update_author(id, read_line("Enter new author: ")),
                    "3" => library.update_category(id, read_line("Enter new category: ")),
                    _ => {
                        println!("Invalid update option.");
                        continue;
                    }
                };
                match result {
                    Ok(()) => println!("Book details updated."),
                    Err(error) => println!("Error: {error}"),
                }
            }
            "5" => match read_id() {
                Some(id) => match library.issue_book(id) {
                    Ok(()) => println!("Book issued successfully."),
                    Err(error) => println!("Error: {error}"),
                },
                None => println!("Invalid Book ID."),
            },
            "6" => match read_id() {
                Some(id) => match library.return_book(id) {
                    Ok(()) => println!("Book returned successfully."),
                    Err(error) => println!("Error: {error}"),
                },
                None => println!("Invalid Book ID."),
            },
            "7" => match read_id() {
                Some(id) => match library.remove_book(id) {
                    Ok(()) => println!("Book removed successfully."),
                    Err(error) => println!("Error: {error}"),
                },
                None => println!("Invalid Book ID."),
            },
            "8" => {
                println!("Thank you for using the Library Inventory System.");
                break;
            }
            _ => println!("Invalid menu selection. Please choose 1 to 8."),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_book(id: u32) -> Book {
        Book::new(
            id,
            "Rust Programming".to_string(),
            "Steve Klabnik".to_string(),
            "Programming".to_string(),
        )
        .unwrap()
    }

    #[test]
    fn adds_book_successfully() {
        let mut library = Library::default();
        assert!(library.add_book(sample_book(1)).is_ok());
        assert_eq!(library.books.len(), 1);
    }

    #[test]
    fn rejects_duplicate_id() {
        let mut library = Library::default();
        library.add_book(sample_book(1)).unwrap();
        assert!(library.add_book(sample_book(1)).is_err());
    }

    #[test]
    fn rejects_empty_title() {
        let result = Book::new(
            1,
            " ".to_string(),
            "Author".to_string(),
            "Category".to_string(),
        );
        assert!(result.is_err());
    }

    #[test]
    fn searches_existing_book() {
        let mut library = Library::default();
        library.add_book(sample_book(1)).unwrap();
        assert!(library.search_by_id(1).is_some());
    }

    #[test]
    fn returns_none_for_missing_book() {
        let library = Library::default();
        assert!(library.search_by_id(99).is_none());
    }

    #[test]
    fn issues_available_book() {
        let mut library = Library::default();
        library.add_book(sample_book(1)).unwrap();
        assert!(library.issue_book(1).is_ok());
        assert_eq!(library.search_by_id(1).unwrap().status, BookStatus::Issued);
    }

    #[test]
    fn does_not_issue_already_issued_book() {
        let mut library = Library::default();
        library.add_book(sample_book(1)).unwrap();
        library.issue_book(1).unwrap();
        assert!(library.issue_book(1).is_err());
    }

    #[test]
    fn returns_issued_book() {
        let mut library = Library::default();
        library.add_book(sample_book(1)).unwrap();
        library.issue_book(1).unwrap();
        assert!(library.return_book(1).is_ok());
        assert_eq!(
            library.search_by_id(1).unwrap().status,
            BookStatus::Available
        );
    }

    #[test]
    fn cannot_remove_issued_book() {
        let mut library = Library::default();
        library.add_book(sample_book(1)).unwrap();
        library.issue_book(1).unwrap();
        assert!(library.remove_book(1).is_err());
    }
}




