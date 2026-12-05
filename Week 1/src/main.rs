use std::io;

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
    fn new(id: u32, title: &str, author: &str, category: &str, status: BookStatus) -> Book {
        Book {
            id,
            title: title.trim().to_string(),
            author: author.trim().to_string(),
            category: category.trim().to_string(),
            status,
        }
    }

    fn is_issued(&self) -> bool {
        match self.status {
            BookStatus::Issued => true,
            _ => false,
        }
    }

    fn status_text(&self) -> String {
        match self.status {
            BookStatus::Available => "Available".to_string(),
            BookStatus::Issued => "Issued".to_string(),
            BookStatus::Maintenance => "Maintenance".to_string(),
        }
    }

    fn print_row(&self) {
        println!(
            "{:<6} {:<28} {:<24} {:<14} {}",
            self.id,
            self.title,
            self.author,
            self.category,
            self.status_text()
        );
    }
}

fn print_header() {
    println!("{:<6} {:<28} {:<24} {:<14} {}", "ID", "Title", "Author", "Category", "Status");
    println!("--------------------------------------------------------------------------------");
}


enum LibraryError {
    DuplicateId(u32),
    EmptyTitle,
    EmptyAuthor,
    BookNotFound(u32),
    AlreadyIssued(u32),
    NotIssued(u32),
    UnderMaintenance(u32),
    CannotRemoveIssued(u32),
}

impl LibraryError {
    fn message(&self) -> String {
        match self {
            LibraryError::DuplicateId(id) => format!("A book with ID {} already exists.", id),
            LibraryError::EmptyTitle => format!("Book title cannot be empty."),
            LibraryError::EmptyAuthor => format!("Author name cannot be empty."),
            LibraryError::BookNotFound(id) => format!("No book found with ID {}.", id),
            LibraryError::AlreadyIssued(id) => format!("Book {} is already issued.", id),
            LibraryError::NotIssued(id) => format!("Book {} is not issued, so it cannot be returned.", id),
            LibraryError::UnderMaintenance(id) => format!("Book {} is under maintenance and cannot be issued.", id),
            LibraryError::CannotRemoveIssued(id) => format!("Book {} is currently issued and cannot be removed.", id),
        }
    }
}

fn check_title(title: &str) -> Result<(), LibraryError> {
    if title.trim().is_empty() {
        return Err(LibraryError::EmptyTitle);
    }
    Ok(())
}

fn check_author(author: &str) -> Result<(), LibraryError> {
    if author.trim().is_empty() {
        return Err(LibraryError::EmptyAuthor);
    }
    Ok(())
}


struct Inventory {
    books: Vec<Book>,
}

impl Inventory {
    fn new() -> Inventory {
        Inventory { books: Vec::new() }
    }

    fn sample() -> Inventory {
        let mut inv = Inventory::new();
        inv.books.push(Book::new(101, "Rust Programming", "Steve Klabnik", "Programming", BookStatus::Available));
        inv.books.push(Book::new(102, "Clean Code", "Robert Martin", "Software", BookStatus::Issued));
        inv.books.push(Book::new(103, "The Pragmatic Programmer", "David Thomas", "Technology", BookStatus::Issued));
        inv.books.push(Book::new(104, "Java Complete Reference", "Herbert Schildt", "Programming", BookStatus::Available));
        inv.books.push(Book::new(105, "Database Systems", "Abraham Silberschatz", "Database", BookStatus::Available));
        inv
    }

    fn find_index(&self, id: u32) -> Option<usize> {
        let mut i = 0;
        while i < self.books.len() {
            if self.books[i].id == id {
                return Some(i);
            }
            i += 1;
        }
        None
    }

    
    fn add_book(&mut self, book: Book) -> Result<(), LibraryError> {
        check_title(&book.title)?; 
        check_author(&book.author)?;

        match self.find_index(book.id) {
            Some(_) => return Err(LibraryError::DuplicateId(book.id)),
            None => {}
        }

        self.books.push(book); 
        Ok(())
    }

    fn all_books(&self) -> &[Book] {
        &self.books[..]
    }


    fn find_by_id(&self, id: u32) -> Option<&Book> {
        match self.find_index(id) {
            Some(i) => Some(&self.books[i]),
            None => None,
        }
    }

    fn search_by_title(&self, keyword: &str) -> Vec<&Book> {
        let keyword = keyword.trim().to_lowercase(); // shadowing: new `keyword`
        let mut found = Vec::new();
        for book in &self.books {
            if book.title.to_lowercase().contains(&keyword) {
                found.push(book); // pushes a reference, the Book is not moved
            }
        }
        found
    }

    fn update_book(
        &mut self,
        id: u32,
        new_title: Option<String>,
        new_author: Option<String>,
        new_category: Option<String>,
    ) -> Result<(), LibraryError> {
        match &new_title {
            Some(t) => check_title(t)?,
            None => {}
        }
        match &new_author {
            Some(a) => check_author(a)?,
            None => {}
        }

        let index = match self.find_index(id) {
            Some(i) => i,
            None => return Err(LibraryError::BookNotFound(id)),
        };

        match new_title {
            Some(t) => self.books[index].title = t.trim().to_string(),
            None => {}
        }
        match new_author {
            Some(a) => self.books[index].author = a.trim().to_string(),
            None => {}
        }
        match new_category {
            Some(c) => self.books[index].category = c.trim().to_string(),
            None => {}
        }
        Ok(())
    }


    fn issue_book(&mut self, id: u32) -> Result<(), LibraryError> {
        let index = match self.find_index(id) {
            Some(i) => i,
            None => return Err(LibraryError::BookNotFound(id)),
        };
        match self.books[index].status {
            BookStatus::Available => {
                self.books[index].status = BookStatus::Issued;
                Ok(())
            }
            BookStatus::Issued => Err(LibraryError::AlreadyIssued(id)),
            BookStatus::Maintenance => Err(LibraryError::UnderMaintenance(id)),
        }
    }

    fn return_book(&mut self, id: u32) -> Result<(), LibraryError> {
        let index = match self.find_index(id) {
            Some(i) => i,
            None => return Err(LibraryError::BookNotFound(id)),
        };
        if self.books[index].is_issued() {
            self.books[index].status = BookStatus::Available;
            Ok(())
        } else {
            Err(LibraryError::NotIssued(id))
        }
    }

    
    fn remove_book(&mut self, id: u32) -> Result<Book, LibraryError> {
        let index = match self.find_index(id) {
            Some(i) => i,
            None => return Err(LibraryError::BookNotFound(id)),
        };
        if self.books[index].is_issued() {
            return Err(LibraryError::CannotRemoveIssued(id));
        }
        Ok(self.books.remove(index))
    }
}


fn read_input(prompt: &str) -> String {
    println!("{}", prompt);
    let mut line = String::new();
    io::stdin().read_line(&mut line).expect("Failed to read input");
    line.trim().to_string()
}

fn read_id(prompt: &str) -> Option<u32> {
    let text = read_input(prompt);
    match text.parse::<u32>() {
        Ok(number) => Some(number),
        Err(_) => None,
    }
}

fn optional(text: String) -> Option<String> {
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

fn print_menu() {
    println!();
    println!("========================================");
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

fn add_book_menu(inv: &mut Inventory) {
    let id = match read_id("Enter Book ID:") {
        Some(id) => id,
        None => {
            println!("Error: Book ID must be a positive whole number.");
            return;
        }
    };
    let title = read_input("Enter Title:");
    let author = read_input("Enter Author:");
    let category = read_input("Enter Category:");
    let maintenance = read_input("Is the book under maintenance? (y/n):");

    let status = if maintenance.to_lowercase() == "y" {
        BookStatus::Maintenance
    } else {
        BookStatus::Available
    };

    // `book` is MOVED into add_book, so we cannot use it on the next line.
    let book = Book::new(id, &title, &author, &category, status);
    match inv.add_book(book) {
        Ok(()) => println!("Book added successfully!"),
        Err(e) => println!("Error: {}", e.message()),
    }
}

fn display_all(inv: &Inventory) {
    let books = inv.all_books();
    if books.len() == 0 {
        println!("No books in the inventory.");
        return;
    }
    print_header();
    for book in books {
        book.print_row();
    }
    println!("Total books: {}", books.len());
}

fn search_menu(inv: &Inventory) {
    println!("1. Search by ID");
    println!("2. Search by Title");
    let choice = read_input("Choice:");

    if choice == "1" {
        match read_id("Enter Book ID:") {
            Some(id) => match inv.find_by_id(id) {
                Some(book) => {
                    print_header();
                    book.print_row();
                }
                None => println!("Book with ID {} does not exist.", id),
            },
            None => println!("Error: Invalid Book ID."),
        }
    } else if choice == "2" {
        let keyword = read_input("Enter title (or part of it):");
        if keyword.is_empty() {
            println!("Error: Search text cannot be empty.");
            return;
        }
        let results = inv.search_by_title(&keyword);
        if results.len() == 0 {
            println!("No books found matching '{}'.", keyword);
        } else {
            print_header();
            for book in results {
                book.print_row();
            }
        }
    } else {
        println!("Invalid search option.");
    }
}

fn update_menu(inv: &mut Inventory) {
    let id = match read_id("Enter Book ID to update:") {
        Some(id) => id,
        None => {
            println!("Error: Invalid Book ID.");
            return;
        }
    };
    match inv.find_by_id(id) {
        Some(_) => {}
        None => {
            println!("Book with ID {} does not exist.", id);
            return;
        }
    }
    println!("(Press Enter to keep the current value)");
    let title = optional(read_input("New Title:"));
    let author = optional(read_input("New Author:"));
    let category = optional(read_input("New Category:"));

    match inv.update_book(id, title, author, category) {
        Ok(()) => println!("Book updated successfully!"),
        Err(e) => println!("Error: {}", e.message()),
    }
}

fn issue_menu(inv: &mut Inventory) {
    match read_id("Enter Book ID to issue:") {
        Some(id) => match inv.issue_book(id) {
            Ok(()) => println!("Book {} issued successfully!", id),
            Err(e) => println!("Error: {}", e.message()),
        },
        None => println!("Error: Invalid Book ID."),
    }
}

fn return_menu(inv: &mut Inventory) {
    match read_id("Enter Book ID to return:") {
        Some(id) => match inv.return_book(id) {
            Ok(()) => println!("Book {} returned successfully!", id),
            Err(e) => println!("Error: {}", e.message()),
        },
        None => println!("Error: Invalid Book ID."),
    }
}

fn remove_menu(inv: &mut Inventory) {
    match read_id("Enter Book ID to remove:") {
        Some(id) => match inv.remove_book(id) {
            // `removed` now OWNS the book. It is dropped when this arm ends.
            Ok(removed) => println!("Removed book: '{}' by {}.", removed.title, removed.author),
            Err(e) => println!("Error: {}", e.message()),
        },
        None => println!("Error: Invalid Book ID."),
    }
}

fn main() {
    let mut inventory = Inventory::sample();

    loop {
        print_menu();
        let choice = read_input("Enter your choice:");

        match choice.as_str() {
            "1" => add_book_menu(&mut inventory),
            "2" => display_all(&inventory),
            "3" => search_menu(&inventory),
            "4" => update_menu(&mut inventory),
            "5" => issue_menu(&mut inventory),
            "6" => return_menu(&mut inventory),
            "7" => remove_menu(&mut inventory),
            "8" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid choice. Please enter a number from 1 to 8."),
        }
    }
}

