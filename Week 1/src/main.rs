use std::io;

#[derive(Debug)]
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
        println!("---------------------------");
        println!("Book ID: {}", self.id);
        println!("Book Title: {}", self.title);
        println!("Author Name: {}", self.author);
        println!("Category: {}", self.category);
        println!("Book Status: {:?}", self.status);
    }
}

fn add_book(books: &mut Vec<Book>) {
    let mut input = String::new();

    println!("Enter Book ID:");
    io::stdin().read_line(&mut input).unwrap();
    let id: u32 = match input.trim().parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid Book ID!");
            return;
        }
    };

    if books.iter().any(|book| book.id == id) {
        println!("Book ID already exists!");
        return;
    }

    let mut title = String::new();
    println!("Enter Book Title:");
    io::stdin().read_line(&mut title).unwrap();

    if title.trim().is_empty() {
        println!("Book title cannot be empty!");
        return;
    }

    let mut author = String::new();
    println!("Enter Author Name:");
    io::stdin().read_line(&mut author).unwrap();

    if author.trim().is_empty() {
        println!("Author name cannot be empty!");
        return;
    }

    let mut category = String::new();
    println!("Enter Category:");
    io::stdin().read_line(&mut category).unwrap();

    let book = Book::new(
        id,
        title.trim().to_string(),
        author.trim().to_string(),
        category.trim().to_string(),
    );

    books.push(book);

    println!("Book added successfully!");
}

fn display_books(books: &Vec<Book>) {
    if books.is_empty() {
        println!("No books available!");
        return;
    }

    for book in books {
        book.display();
    }
}


fn search_by_id(books: &Vec<Book>) {
    let mut input = String::new();

    println!("Enter Book ID to search:");
    io::stdin().read_line(&mut input).unwrap();

    let id: u32 = match input.trim().parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid Book ID!");
            return;
        }
    };

    match books.iter().find(|book| book.id == id) {
        Some(book) => {
            println!("Book Found!");
            book.display();
        }
        None => {
            println!("Book not found!");
        }
    }
}


fn search_by_title(books: &Vec<Book>) {
    let mut input = String::new();

    println!("Enter Book Title to search:");
    io::stdin().read_line(&mut input).unwrap();

    let title = input.trim().to_lowercase();

    let mut found = false;

    for book in books {
        if book.title.to_lowercase().contains(&title) {
            book.display();
            found = true;
        }
    }

    if !found {
        println!("Book not found!");
    }
}

fn update_book(books: &mut Vec<Book>) {
    let mut input = String::new();

    println!("Enter Book ID to update:");
    io::stdin().read_line(&mut input).unwrap();

    let id: u32 = match input.trim().parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid Book ID!");
            return;
        }
    };

    let book = match books.iter_mut().find(|book| book.id == id) {
        Some(book) => book,
        None => {
            println!("Book not found!");
            return;
        }
    };

    println!("1. Update Title");
    println!("2. Update Author");
    println!("3. Update Category");

    let mut choice = String::new();
    println!("Enter your choice:");
    io::stdin().read_line(&mut choice).unwrap();

    let mut new_value = String::new();

    match choice.trim() {
        "1" => {
            println!("Enter New Title:");
            io::stdin().read_line(&mut new_value).unwrap();

            if new_value.trim().is_empty() {
                println!("Title cannot be empty!");
                return;
            }

            book.title = new_value.trim().to_string();
            println!("Title updated successfully!");
        }

        "2" => {
            println!("Enter New Author Name:");
            io::stdin().read_line(&mut new_value).unwrap();

            if new_value.trim().is_empty() {
                println!("Author cannot be empty!");
                return;
            }

            book.author = new_value.trim().to_string();
            println!("Author updated successfully!");
        }

        "3" => {
            println!("Enter New Category:");
            io::stdin().read_line(&mut new_value).unwrap();

            book.category = new_value.trim().to_string();
            println!("Category updated successfully!");
        }

        _ => println!("Invalid choice!"),
    }
}

fn issue_book(books: &mut Vec<Book>) {
    let mut input = String::new();

    println!("Enter Book ID to issue:");
    io::stdin().read_line(&mut input).unwrap();

    let id: u32 = match input.trim().parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid Book ID!");
            return;
        }
    };

    match books.iter_mut().find(|book| book.id == id) {
        Some(book) => match book.status {
            BookStatus::Available => {
                book.status = BookStatus::Issued;
                println!("Book issued successfully!");
            }
            BookStatus::Issued => {
                println!("Book is already issued!");
            }
            BookStatus::Maintenance => {
                println!("Book is under maintenance and cannot be issued!");
            }
        },
        None => {
            println!("Book not found!");
        }
    }
}

fn return_book(books: &mut Vec<Book>) {
    let mut input = String::new();

    println!("Enter Book ID to return:");
    io::stdin().read_line(&mut input).unwrap();

    let id: u32 = match input.trim().parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid Book ID!");
            return;
        }
    };

    match books.iter_mut().find(|book| book.id == id) {
        Some(book) => match book.status {
            BookStatus::Issued => {
                book.status = BookStatus::Available;
                println!("Book returned successfully!");
            }
            BookStatus::Available => {
                println!("This book is not issued!");
            }
            BookStatus::Maintenance => {
                println!("This book is under maintenance!");
            }
        },
        None => {
            println!("Book not found!");
        }
    }
}


fn remove_book(books: &mut Vec<Book>) {
    let mut input = String::new();

    println!("Enter Book ID to remove:");
    io::stdin().read_line(&mut input).unwrap();

    let id: u32 = match input.trim().parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid Book ID!");
            return;
        }
    };

    match books.iter().position(|book| book.id == id) {
        Some(index) => {
            match books[index].status {
                BookStatus::Available | BookStatus::Maintenance => {
                    books.remove(index);
                    println!("Book removed successfully!");
                }
                BookStatus::Issued => {
                    println!("Cannot remove an issued book!");
                }
            }
        }
        None => {
            println!("Book not found!");
        }
    }
}
fn main() {
    let mut books: Vec<Book> = Vec::new();

    loop {
        println!("\n===== LIBRARY MANAGEMENT SYSTEM =====");
        println!("1. Add Book");
        println!("2. Display All Books");
        println!("3. Search Book by ID");
        println!("4. Search Book by Title");
        println!("5. Update Book");
        println!("6. Issue Book");
        println!("7. Return Book");
        println!("8. Remove Book");
        println!("9. Exit");

        let mut choice = String::new();

        println!("Enter your choice:");
        io::stdin().read_line(&mut choice).unwrap();

        match choice.trim() {
            "1" => add_book(&mut books),
            "2" => display_books(&books),
            "3" => search_by_id(&books),
            "4" => search_by_title(&books),
            "5" => update_book(&mut books),
            "6" => issue_book(&mut books),
            "7" => return_book(&mut books),
            "8" => remove_book(&mut books),
            "9" => {
                println!("Exiting Library System...");
                break;
            }
            _ => println!("Invalid choice! Try again."),
        }
    }
}
