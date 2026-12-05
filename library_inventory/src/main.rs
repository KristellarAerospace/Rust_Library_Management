use std::io::{self, Write};

#[derive(Debug, PartialEq)]
enum BookStatus {
    Available,
    Issued,
    #[allow(dead_code)]
    Maintenance,
}

#[derive(Debug)]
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

    fn display(&self) {
        println!(
            "ID: {} | Title: {} | Author: {} | Category: {} | Status: {:?}",
            self.id, self.title, self.author, self.category, self.status
        );
    }
}

fn add_book(books: &mut Vec<Book>, book: Book) -> Result<(), String> {
    for existing in books.iter() {
        if existing.id == book.id {
            return Err("A book with this ID already exists.".to_string());
        }
    }
    books.push(book);
    Ok(())
}

fn display_books(books: &[Book]) {
    if books.is_empty() {
        println!("The inventory is empty.");
        return;
    }
    println!("\n--- LIBRARY INVENTORY ---");
    for book in books {
        book.display();
    }
}

fn find_book_by_id(books: &[Book], id: u32) -> Option<&Book> {
    for book in books {
        if book.id == id {
            return Some(book);
        }
    }
    None
}

fn find_books_by_title(books: &[Book], search_text: &str) -> bool {
    let query = search_text.to_lowercase();
    let mut found = false;
    for book in books {
        if book.title.to_lowercase().contains(&query) {
            book.display();
            found = true;
        }
    }
    found
}

fn update_book(books: &mut [Book], id: u32, field: u32, new_value: String) -> Result<(), String> {
    if new_value.trim().is_empty() {
        return Err("The new value cannot be empty.".to_string());
    }
    if field < 1 || field > 3 {
        return Err("Invalid update option.".to_string());
    }
    for book in books.iter_mut() {
        if book.id == id {
            match field {
                1 => book.title = new_value,
                2 => book.author = new_value,
                _ => book.category = new_value,
            }
            return Ok(());
        }
    }
    Err("Book not found.".to_string())
}

fn issue_book(books: &mut [Book], id: u32) -> Result<(), String> {
    for book in books.iter_mut() {
        if book.id == id {
            return match book.status {
                BookStatus::Available => {
                    book.status = BookStatus::Issued;
                    Ok(())
                }
                BookStatus::Issued => Err("This book is already issued.".to_string()),
                BookStatus::Maintenance => {
                    Err("A book under maintenance cannot be issued.".to_string())
                }
            };
        }
    }
    Err("Book not found.".to_string())
}

fn return_book(books: &mut [Book], id: u32) -> Result<(), String> {
    for book in books.iter_mut() {
        if book.id == id {
            return match book.status {
                BookStatus::Issued => {
                    book.status = BookStatus::Available;
                    Ok(())
                }
                BookStatus::Available => Err("This book is not currently issued.".to_string()),
                BookStatus::Maintenance => Err("This book is under maintenance.".to_string()),
            };
        }
    }
    Err("Book not found.".to_string())
}

fn remove_book(books: &mut Vec<Book>, id: u32) -> Result<Book, String> {
    let mut position: Option<usize> = None;
    let mut index = 0;
    for book in books.iter() {
        if book.id == id {
            position = Some(index);
            break;
        }
        index += 1;
    }

    match position {
        Some(i) => {
            if books[i].status == BookStatus::Issued {
                return Err("An issued book cannot be removed.".to_string());
            }
            Ok(books.remove(i))
        }
        None => Err("Book not found.".to_string()),
    }
}

fn read_input(prompt: &str) -> String {
    print!("{}", prompt);
    let _ = io::stdout().flush();

    let mut input = String::new();
    match io::stdin().read_line(&mut input) {
        Ok(_) => input.trim().to_string(),
        Err(_) => String::new(),
    }
}

fn read_book_id() -> Result<u32, String> {
    let input = read_input("Enter Book ID: ");
    match input.parse::<u32>() {
        Ok(id) => {
            if id > 0 {
                Ok(id)
            } else {
                Err("Book ID must be greater than zero.".to_string())
            }
        }
        Err(_) => Err("Invalid Book ID. Please enter a positive whole number.".to_string()),
    }
}

fn print_menu() {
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

fn handle_add_book(books: &mut Vec<Book>) {
    let id = match read_book_id() {
        Ok(id) => id,
        Err(err) => {
            println!("Error: {}", err);
            return;
        }
    };

    let title = read_input("Enter Book Title: ");
    let author = read_input("Enter Author Name: ");
    let category = read_input("Enter Category: ");

    let book = match Book::new(id, title, author, category) {
        Ok(book) => book,
        Err(err) => {
            println!("Error: {}", err);
            return;
        }
    };

    match add_book(books, book) {
        Ok(()) => println!("Book added successfully."),
        Err(err) => println!("Error: {}", err),
    }
}

fn handle_search_book(books: &[Book]) {
    println!("1. Search by Book ID");
    println!("2. Search by Book Title");
    let choice = read_input("Enter your choice: ");

    match choice.as_str() {
        "1" => match read_book_id() {
            Ok(id) => match find_book_by_id(books, id) {
                Some(book) => book.display(),
                None => println!("Book not found."),
            },
            Err(err) => println!("Error: {}", err),
        },
        "2" => {
            let query = read_input("Enter title or part of title: ");
            if query.trim().is_empty() {
                println!("Search text cannot be empty.");
            } else if !find_books_by_title(books, &query) {
                println!("No matching books found.");
            }
        }
        _ => println!("Invalid search option."),
    }
}

fn handle_update_book(books: &mut [Book]) {
    let id = match read_book_id() {
        Ok(id) => id,
        Err(err) => {
            println!("Error: {}", err);
            return;
        }
    };

    println!("1. Update Title");
    println!("2. Update Author");
    println!("3. Update Category");
    let field_input = read_input("Choose field to update: ");
    let field = match field_input.parse::<u32>() {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid update option.");
            return;
        }
    };

    let new_value = read_input("Enter new value: ");
    match update_book(books, id, field, new_value) {
        Ok(()) => println!("Book details updated successfully."),
        Err(err) => println!("Error: {}", err),
    }
}

fn handle_issue_book(books: &mut [Book]) {
    match read_book_id() {
        Ok(id) => match issue_book(books, id) {
            Ok(()) => println!("Book issued successfully."),
            Err(err) => println!("Error: {}", err),
        },
        Err(err) => println!("Error: {}", err),
    }
}

fn handle_return_book(books: &mut [Book]) {
    match read_book_id() {
        Ok(id) => match return_book(books, id) {
            Ok(()) => println!("Book returned successfully."),
            Err(err) => println!("Error: {}", err),
        },
        Err(err) => println!("Error: {}", err),
    }
}

fn handle_remove_book(books: &mut Vec<Book>) {
    match read_book_id() {
        Ok(id) => match remove_book(books, id) {
            Ok(removed) => println!("Removed book: {}", removed.title),
            Err(err) => println!("Error: {}", err),
        },
        Err(err) => println!("Error: {}", err),
    }
}

fn main() {
    let mut books = Vec::new();

    loop {
        print_menu();
        let choice = read_input("Enter your choice: ");

        match choice.as_str() {
            "1" => handle_add_book(&mut books),
            "2" => display_books(&books),
            "3" => handle_search_book(&books),
            "4" => handle_update_book(&mut books),
            "5" => handle_issue_book(&mut books),
            "6" => handle_return_book(&mut books),
            "7" => handle_remove_book(&mut books),
            "8" => {
                println!("Thank you for using the Library Inventory System.");
                break;
            }
            _ => println!("Invalid menu selection. Please choose 1 to 8."),
        }
    }
}
