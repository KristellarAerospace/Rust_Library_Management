use std::io;

#[derive(Debug)]
struct Book {
    book_id: u32,
    book_title: String,
    author_name: String,
    category: String,
    book_status: BookStatus,
}

#[derive(Debug)]
enum BookStatus {
    Available,
    Issued,
    Maintenance,
}

impl Book {
    fn new_book(
        books: &Vec<Book>,
        book_id: u32,
        book_title: String,
        author_name: String,
        category: String,
        book_status: BookStatus,
    ) -> Result<Book, String> {
        if books.iter().any(|book| book.book_id == book_id) {
            return Err(format!("Book ID {} already exists.", book_id));
        }

        if book_title.trim().is_empty() {
            return Err(String::from("Book title cannot be empty"));
        }

        if author_name.trim().is_empty() {
            return Err(String::from("Author name cannot be empty"));
        }

        Ok(Book {
            book_id,
            book_title,
            author_name,
            category,
            book_status,
        })
    }

    fn display_book_details(&self) {
        println!("Book ID: {}", self.book_id);
        println!("Title: {}", self.book_title);
        println!("Author: {}", self.author_name);
        println!("Category: {}", self.category);
        println!("Status: {:?}", self.book_status);
    }

    fn search_by_id(
        books: &Vec<Book>,
        book_id: u32,
    ) -> Option<&Book> {
        books.iter().find(|book| book.book_id == book_id)
    }

    fn search_by_title<'a>(
        books: &'a Vec<Book>,
        title: &str,
    ) -> Option<&'a Book> {
        books
            .iter()
            .find(|book| book.book_title.eq_ignore_ascii_case(title))
    }

    fn update_book(
        books: &mut Vec<Book>,
        book_id: u32,
        new_title: Option<String>,
        new_author: Option<String>,
        new_category: Option<String>,
    ) -> Result<(), String> {
        let book = books
            .iter_mut()
            .find(|book| book.book_id == book_id)
            .ok_or(format!("Book ID {} does not exist.", book_id))?;

        if let Some(title) = new_title {
            if title.trim().is_empty() {
                return Err(String::from("Book title cannot be empty"));
            }

            book.book_title = title;
        }

        if let Some(author) = new_author {
            if author.trim().is_empty() {
                return Err(String::from("Author name cannot be empty"));
            }

            book.author_name = author;
        }

        if let Some(category) = new_category {
            book.category = category;
        }

        Ok(())
    }

    fn issue_book(
        books: &mut Vec<Book>,
        book_id: u32,
    ) -> Result<(), String> {
        let book = books
            .iter_mut()
            .find(|book| book.book_id == book_id)
            .ok_or(format!("Book ID {} does not exist.", book_id))?;

        match book.book_status {
            BookStatus::Available => {
                book.book_status = BookStatus::Issued;
                Ok(())
            }

            BookStatus::Issued => Err(format!(
                "Book ID {} is already issued.",
                book_id
            )),

            BookStatus::Maintenance => Err(format!(
                "Book ID {} cannot be issued because it is under maintenance.",
                book_id
            )),
        }
    }

    fn return_book(
        books: &mut Vec<Book>,
        book_id: u32,
    ) -> Result<(), String> {
        let book = books
            .iter_mut()
            .find(|book| book.book_id == book_id)
            .ok_or(format!("Book ID {} does not exist.", book_id))?;

        match book.book_status {
            BookStatus::Issued => {
                book.book_status = BookStatus::Available;
                Ok(())
            }

            BookStatus::Available => Err(format!(
                "Book ID {} cannot be returned because it is not currently issued.",
                book_id
            )),

            BookStatus::Maintenance => Err(format!(
                "Book ID {} is under maintenance and cannot be returned.",
                book_id
            )),
        }
    }

    fn remove_book(
        books: &mut Vec<Book>,
        book_id: u32,
    ) -> Result<(), String> {
        let index = books
            .iter()
            .position(|book| book.book_id == book_id)
            .ok_or(format!("Book ID {} does not exist.", book_id))?;

        match books[index].book_status {
            BookStatus::Available | BookStatus::Maintenance => {
                books.remove(index);
                Ok(())
            }

            BookStatus::Issued => Err(format!(
                "Book ID {} cannot be removed because it is currently issued.",
                book_id
            )),
        }
    }
}

fn display_menu() {
    println!("\n========================================");
    println!("        LIBRARY INVENTORY SYSTEM");
    println!("========================================");
    println!("1. Add New Book");
    println!("2. Display All Books");
    println!("3. Search Book");
    println!("4. Update Book Details");
    println!("5. Issue Book");
    println!("6. Return Book");
    println!("7. Remove Book");
    println!("8. Exit");
    println!("========================================");
    print!("Enter your choice: ");
}

fn read_input() -> String {
    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    input.trim().to_string()
}

fn main() {
    let mut books: Vec<Book> = Vec::new();

    loop {
        display_menu();

        let choice = read_input();

        match choice.trim().parse::<u32>() {
            Ok(1) => {
                println!("Enter Book ID:");
                let book_id: u32 = match read_input().parse() {
                    Ok(id) => id,
                    Err(_) => {
                        println!("Invalid Book ID.");
                        continue;
                    }
                };

                println!("Enter Book Title:");
                let title = read_input();

                println!("Enter Author Name:");
                let author = read_input();

                println!("Enter Category:");
                let category = read_input();

                match Book::new_book(
                    &books,
                    book_id,
                    title,
                    author,
                    category,
                    BookStatus::Available,
                ) {
                    Ok(book) => {
                        books.push(book);
                        println!("Book added successfully.");
                    }
                    Err(err) => println!("{}", err),
                }
            }

            Ok(2) => {
                if books.is_empty() {
                    println!("No books available.");
                } else {
                    for book in &books {
                        println!("----------------------");
                        book.display_book_details();
                    }
                }
            }

            Ok(3) => {
                println!("Search By:");
                println!("1. Book ID");
                println!("2. Book Title");

                let search_choice = read_input();

                match search_choice.trim() {
                    "1" => {
                        println!("Enter Book ID:");

                        let id: u32 = match read_input().parse() {
                            Ok(id) => id,
                            Err(_) => {
                                println!("Invalid Book ID.");
                                continue;
                            }
                        };

                        match Book::search_by_id(&books, id) {
                            Some(book) => book.display_book_details(),
                            None => println!("Book not found."),
                        }
                    }

                    "2" => {
                        println!("Enter Book Title:");

                        let title = read_input();

                        match Book::search_by_title(&books, &title) {
                            Some(book) => book.display_book_details(),
                            None => println!("Book not found."),
                        }
                    }

                    _ => println!("Invalid choice."),
                }
            }

            Ok(4) => {
                println!("Enter Book ID to update:");

                let id: u32 = match read_input().parse() {
                    Ok(id) => id,
                    Err(_) => {
                        println!("Invalid Book ID.");
                        continue;
                    }
                };

                println!("Enter New Title:");
                let title = read_input();

                println!("Enter New Author:");
                let author = read_input();

                println!("Enter New Category:");
                let category = read_input();

                match Book::update_book(
                    &mut books,
                    id,
                    Some(title),
                    Some(author),
                    Some(category),
                ) {
                    Ok(_) => println!("Book updated successfully."),
                    Err(err) => println!("{}", err),
                }
            }

            Ok(5) => {
                println!("Enter Book ID to issue:");

                let id: u32 = match read_input().parse() {
                    Ok(id) => id,
                    Err(_) => {
                        println!("Invalid Book ID.");
                        continue;
                    }
                };

                match Book::issue_book(&mut books, id) {
                    Ok(_) => println!("Book issued successfully."),
                    Err(err) => println!("{}", err),
                }
            }

            Ok(6) => {
                println!("Enter Book ID to return:");

                let id: u32 = match read_input().parse() {
                    Ok(id) => id,
                    Err(_) => {
                        println!("Invalid Book ID.");
                        continue;
                    }
                };

                match Book::return_book(&mut books, id) {
                    Ok(_) => println!("Book returned successfully."),
                    Err(err) => println!("{}", err),
                }
            }

            Ok(7) => {
                println!("Enter Book ID to remove:");

                let id: u32 = match read_input().parse() {
                    Ok(id) => id,
                    Err(_) => {
                        println!("Invalid Book ID.");
                        continue;
                    }
                };

                match Book::remove_book(&mut books, id) {
                    Ok(_) => println!("Book removed successfully."),
                    Err(err) => println!("{}", err),
                }
            }

            Ok(8) => {
                println!("Exiting Library Inventory System...");
                break;
            }

            _ => {
                println!("Invalid menu selection.");
            }
        }
    }
}