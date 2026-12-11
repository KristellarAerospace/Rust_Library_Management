
use std::io;

#[derive(Debug, PartialEq)]
enum Status {
    Available,
    Issued,
}

struct Book {
    id: u32,
    name: String,
    author: String,
    status: Status,
}

fn get_input(message: &str) -> String {
    let mut input = String::new();
    print!("{}", message);
    io::Write::flush(&mut io::stdout()).unwrap();

    match io::stdin().read_line(&mut input) {
        Ok(0) => std::process::exit(0),
        Ok(_) => input.trim().to_string(),
        Err(_) => String::new(),
    }
}

fn get_id(message: &str) -> Option<u32> {
    let input = get_input(message);

    match input.parse::<u32>() {
        Ok(id) if id > 0 => Some(id),
        _ => {
            println!("Invalid Book ID!");
            None
        }
    }
}

fn add_book(books: &mut Vec<Book>) {
    let id = match get_id("Enter Book ID: ") {
        Some(id) => id,
        None => return,
    };

    if books.iter().any(|book| book.id == id) {
        println!("Book ID already exists!");
        return;
    }

    let name = get_input("Enter Book Name: ");
    if name.is_empty() {
        println!("Book name cannot be empty!");
        return;
    }

    let author = get_input("Enter Author Name: ");
    if author.is_empty() {
        println!("Author name cannot be empty!");
        return;
    }

    books.push(Book {
        id,
        name,
        author,
        status: Status::Available,
    });

    println!("Book added successfully!");
}

fn search_book(books: &Vec<Book>) {
    let id = match get_id("Enter Book ID to search: ") {
        Some(id) => id,
        None => return,
    };

    match books.iter().find(|book| book.id == id) {
        Some(book) => {
            println!("\nBook Found!");
            println!("ID: {}", book.id);
            println!("Name: {}", book.name);
            println!("Author: {}", book.author);
            println!("Status: {:?}", book.status);
        }
        None => println!("Book not found!"),
    }
}

fn update_book(books: &mut Vec<Book>) {
    let id = match get_id("Enter Book ID to update: ") {
        Some(id) => id,
        None => return,
    };

    match books.iter_mut().find(|book| book.id == id) {
        Some(book) => {
            println!("Current Name: {}", book.name);
            println!("Current Author: {}", book.author);

            let name = get_input("Enter New Book Name: ");
            let author = get_input("Enter New Author Name: ");

            if name.is_empty() || author.is_empty() {
                println!("Name and Author cannot be empty!");
                return;
            }

            book.name = name;
            book.author = author;

            println!("Book updated successfully!");
        }
        None => println!("Book not found!"),
    }
}

fn issue_book(books: &mut Vec<Book>) {
    let id = match get_id("Enter Book ID to issue: ") {
        Some(id) => id,
        None => return,
    };

    match books.iter_mut().find(|book| book.id == id) {
        Some(book) => {
            if book.status == Status::Available {
                book.status = Status::Issued;
                println!("Book issued successfully!");
            } else {
                println!("Book is already issued!");
            }
        }
        None => println!("Book not found!"),
    }
}

fn return_book(books: &mut Vec<Book>) {
    let id = match get_id("Enter Book ID to return: ") {
        Some(id) => id,
        None => return,
    };

    match books.iter_mut().find(|book| book.id == id) {
        Some(book) => {
            if book.status == Status::Issued {
                book.status = Status::Available;
                println!("Book returned successfully!");
            } else {
                println!("Book is already available!");
            }
        }
        None => println!("Book not found!"),
    }
}

fn display_books(books: &Vec<Book>) {
    if books.is_empty() {
        println!("No books in the library!");
        return;
    }

    println!("\n===== ALL BOOKS =====");

    for book in books {
        println!("\nBook ID: {}", book.id);
        println!("Book Name: {}", book.name);
        println!("Author: {}", book.author);
        println!("Status: {:?}", book.status);
    }
}

fn display_available(books: &Vec<Book>) {
    let mut found = false;

    println!("\n===== AVAILABLE BOOKS =====");

    for book in books {
        if book.status == Status::Available {
            println!("ID: {}", book.id);
            println!("Name: {}", book.name);
            println!("Author: {}", book.author);
            found = true;
        }
    }

    if !found {
        println!("No available books!");
    }
}

fn display_issued(books: &Vec<Book>) {
    let mut found = false;

    println!("\n===== ISSUED BOOKS =====");

    for book in books {
        if book.status == Status::Issued {
            println!("ID: {}", book.id);
            println!("Name: {}", book.name);
            println!("Author: {}", book.author);
            found = true;
        }
    }

    if !found {
        println!("No issued books!");
    }
}

fn main() {
    let mut books: Vec<Book> = Vec::new();

    loop {
        println!("\n===== LIBRARY MANAGEMENT SYSTEM =====");
        println!("1. Add New Book");
        println!("2. Search Book");
        println!("3. Update Book Details");
        println!("4. Issue Book");
        println!("5. Return Book");
        println!("6. Display All Books");
        println!("7. Display Available Books");
        println!("8. Display Issued Books");
        println!("9. Exit");

        let choice = get_input("Enter your choice: ");

        match choice.as_str() {
            "1" => add_book(&mut books),
            "2" => search_book(&books),
            "3" => update_book(&mut books),
            "4" => issue_book(&mut books),
            "5" => return_book(&mut books),
            "6" => display_books(&books),
            "7" => display_available(&books),
            "8" => display_issued(&books),
            "9" => {
                println!("Thank you for using the Library System!");
                break;
            }
            _ => println!("Invalid choice! Please enter 1 to 9."),
        }
    }
}
