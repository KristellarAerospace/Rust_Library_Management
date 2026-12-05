use std::fmt;
use std::io::{self, Write};


#[derive(Debug, PartialEq)]
enum BookStatus {
    Available,
    Issued,
}


impl fmt::Display for BookStatus {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            BookStatus::Available => write!(f, "Available"),
            BookStatus::Issued => write!(f, "Issued"),
        }
    }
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
}

struct Library {
    books: Vec<Book>,
}

impl Library {
    fn new() -> Self {
        Library { books: Vec::new() }
    }

    fn add_book(&mut self, id: u32, title: String, author: String, category: String) {
        if self.books.iter().any(|b| b.id == id) {
            println!("Error: Book ID {} already exists.", id);
            return;
        }
        let book = Book::new(id, title, author, category);
        self.books.push(book);
        println!("\n\nBook added successfully!\n");
    }

    fn display_books(&self) {
        if self.books.is_empty() {
            println!("No books in the library.");
            return;
        }
        println!("\n==================Book List=======================");
        for book in &self.books {
            println!(
                "ID: {} | Title: {} | Author: {} | Category: {} | Status: {}",
                book.id, book.title, book.author, book.category, book.status
            );
        }

        println!("\n==================================================\n\n");
    }

    fn issue_book(&mut self, id: u32) {
        match self.books.iter_mut().find(|b| b.id == id) {
            Some(book) if book.status == BookStatus::Available => {
                book.status = BookStatus::Issued;
                println!("Book '{}' issued successfully!", book.title);
            }
            Some(book) => println!("Book '{}' is already issued.", book.title),
            None => println!("Book with ID {} not found.", id),
        }
    }

    fn return_book(&mut self, id: u32) {
        match self.books.iter_mut().find(|b| b.id == id) {
            Some(book) if book.status == BookStatus::Issued => {
                book.status = BookStatus::Available;
                println!("Book '{}' returned successfully!", book.title);
            }
            Some(book) => println!("Book '{}' is already available in the library.", book.title),
            None => println!("Book with ID {} not found.", id),
        }
    }
}

fn read_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");
    input.trim().to_string()
}

fn main() {
    let mut library = Library::new();

    loop {
        println!("========Library Inventory Management System=========");
        println!("\n1. Add a Book");
        println!("2. Display All Book");
        println!("3. Issue Book");
        println!("4. Return Book");
        println!("5. Exit");
        println!("====================================================");
  

        let choice = read_input("Enter your choice: ");

        match choice.as_str() {
            "1" => {
                let id_str = read_input("Enter Book ID: ");
                if let Ok(id) = id_str.parse::<u32>() {
                    let title = read_input("Enter Book Title: ");
                    let author = read_input("Enter Author Name: ");
                    let category = read_input("Enter Category: ");
                    library.add_book(id, title, author, category);
                } else {
                    println!("Invalid ID. Please enter a numeric value.");
                }
            }
            "2" => library.display_books(),
            "3" => {
                let id_str = read_input("Enter Book ID to issue: ");
                if let Ok(id) = id_str.parse::<u32>() {
                    library.issue_book(id);
                } else {
                    println!("Invalid ID.");
                }
            }
            "4" => {
                let id_str = read_input("Enter Book ID to return: ");
                if let Ok(id) = id_str.parse::<u32>() {
                    library.return_book(id);
                } else {
                    println!("Invalid ID.");
                }
            }
            "5" => {
                println!("Exiting program.");
                break;
            }
            _ => println!("Invalid choice! Please enter 1 to 5."),
        }
    }
}
