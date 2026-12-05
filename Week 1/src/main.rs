// Library inventory Management System
// CLI application
// store book records using Vec<Book>
// prevent duplicate book ids, manage availability during issue
// struct, enum, data tyes, collections, ownership, borrowing, options, error handling
// book struct: id: u32, title: String, author: string, category: String, status: Book Status /
// bookStatus is enum:  Available and issues /
// method to display book info /
// store books inside Vec<Book>
// at lest 5 books /
// prevent empty book titles and duplicate ids
// function to display book using refrences
// function: search boom by ID, without transfer of ownership
// function to issue a book by modifying status through mutable refrences
// error: book not found, duplicate id, already issued, invalid input
// takes user CLI input to perform activities

use std::fmt;
use std::io::{self, Write};

#[derive(Debug, PartialEq)]
enum BookStatus {
    Available,
    Issued,
}

impl fmt::Display for BookStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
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
    fn display(&self) {
        println!(
            "[ID: {}] \"{}\" by {} | Category: {} | Status: {}",
            self.id, self.title, self.author, self.category, self.status
        );
    }
}

enum LibraryError {
    BookNotFound,
    DuplicateId,
    AlreadyIssued,
    EmptyTitle,
    InvalidInput(String),
}

impl fmt::Display for LibraryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LibraryError::BookNotFound => write!(f, "Error: Book with that ID was not found."),
            LibraryError::DuplicateId => write!(f, "Error: A book with this ID already exists."),
            LibraryError::AlreadyIssued => write!(f, "Error: This book is already issued."),
            LibraryError::EmptyTitle => write!(f, "Error: Book title cannot be empty."),
            LibraryError::InvalidInput(msg) => write!(f, "Invalid Input: {}", msg),
        }
    }
}


fn display_all_books(books: &[Book]) {
    if books.is_empty() {
        println!("The library is currently empty.");
        return;
    }
    println!("\nLibrary Inventory");
    for book in books {
        book.display();
    }
}

fn search_book_by_id(books: &[Book], id: u32) -> Option<&Book> {
    for book in books {
        if book.id == id {
            return Some(book);
        }
    }
    None
}

fn add_book(
    books: &mut Vec<Book>,
    id: u32,
    title: String,
    author: String,
    category: String,
) -> Result<(), LibraryError> {
    if title.trim().is_empty() {
        return Err(LibraryError::EmptyTitle);
    }

    if search_book_by_id(books, id).is_some() {
        return Err(LibraryError::DuplicateId);
    }

    books.push(Book {
        id,
        title: title.trim().to_string(),
        author: author.trim().to_string(),
        category: category.trim().to_string(),
        status: BookStatus::Available,
    });

    Ok(())
}

fn issue_book(books: &mut Vec<Book>, id: u32) -> Result<(), LibraryError> {
    for book in books.iter_mut() {
        if book.id == id {
            return match book.status {
                BookStatus::Available => {
                    book.status = BookStatus::Issued;
                    Ok(())
                }
                BookStatus::Issued => Err(LibraryError::AlreadyIssued),
            };
        }
    }
    Err(LibraryError::BookNotFound)
}


fn read_string(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap(); 
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap_or(0);
    input.trim().to_string()
}

fn read_u32(prompt: &str) -> Result<u32, LibraryError> {
    let input = read_string(prompt);
    input
        .parse::<u32>()
        .map_err(|_| LibraryError::InvalidInput("Please enter a valid positive number.".to_string()))
}


fn main() {
    let mut library: Vec<Book> = vec![
        Book {
            id: 101,
            title: String::from("The Art of War"),
            author: String::from("Tsun Zu"),
            category: String::from("War"),
            status: BookStatus::Available,
        },
        Book {
            id: 102,
            title: String::from("The Art of Deception"),
            author: String::from("Kevin D. Mitnick"),
            category: String::from("Social Engineering"),
            status: BookStatus::Available,
        },
        Book {
            id: 103,
            title: String::from("Politics"),
            author: String::from("Aristotle"),
            category: String::from("Philosophy"),
            status: BookStatus::Issued,
        },
        Book {
            id: 104,
            title: String::from("1984"),
            author: String::from("George Orwell"),
            category: String::from("Fiction"),
            status: BookStatus::Available,
        },
        Book {
            id: 105,
            title: String::from("Bakula"),
            author: String::from("Sudha Murthy"),
            category: String::from("Fiction"),
            status: BookStatus::Issued,
        },
    ];

    loop {
        println!("\nLibrary Management System");
        println!("1. Display all books");
        println!("2. Add a new book");
        println!("3. Search book by ID");
        println!("4. Issue a book");
        println!("5. Exit");

        let choice = read_string("Select an option (1-5): ");

        match choice.as_str() {
            "1" => display_all_books(&library),

            "2" => {
                let id = match read_u32("Enter Book ID: ") {
                    Ok(num) => num,
                    Err(e) => {
                        println!("{}", e);
                        continue;
                    }
                };
                let title = read_string("Enter Title: ");
                let author = read_string("Enter Author: ");
                let category = read_string("Enter Category: ");

                match add_book(&mut library, id, title, author, category) {
                    Ok(()) => println!("Success: Book added to the library!"),
                    Err(e) => println!("{}", e),
                }
            }

            "3" => {
                let id = match read_u32("Enter Book ID to search: ") {
                    Ok(num) => num,
                    Err(e) => {
                        println!("{}", e);
                        continue;
                    }
                };

                match search_book_by_id(&library, id) {
                    Some(book) => {
                        println!("Book Found:");
                        book.display();
                    }
                    None => println!("{}", LibraryError::BookNotFound),
                }
            }

            "4" => {
                let id = match read_u32("Enter Book ID to issue: ") {
                    Ok(num) => num,
                    Err(e) => {
                        println!("{}", e);
                        continue;
                    }
                };

                match issue_book(&mut library, id) {
                    Ok(()) => println!("Success: Book ID {} has been issued.", id),
                    Err(e) => println!("{}", e),
                }
            }

            "5" => {
                println!("Exiting Library System.");
                break;
            }

            _ => println!("{}", LibraryError::InvalidInput("Choose a number between 1 and 5.".to_string())),
        }
    }
}

