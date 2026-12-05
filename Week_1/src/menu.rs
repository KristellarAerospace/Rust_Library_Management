use std::io::{self, Write};

use crate::book::{Book, BookStatus};
use crate::errors::LibraryError;
use crate::inventory::Inventory;

/// Represents a validated main menu selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MenuAction {
    AddBook,
    DisplayAll,
    SearchBook,
    UpdateBook,
    IssueBook,
    ReturnBook,
    RemoveBook,
    Exit,
}

fn parse_menu_action(raw: &str) -> Result<MenuAction, LibraryError> {
    match raw.trim() {
        "1" => Ok(MenuAction::AddBook),
        "2" => Ok(MenuAction::DisplayAll),
        "3" => Ok(MenuAction::SearchBook),
        "4" => Ok(MenuAction::UpdateBook),
        "5" => Ok(MenuAction::IssueBook),
        "6" => Ok(MenuAction::ReturnBook),
        "7" => Ok(MenuAction::RemoveBook),
        "8" => Ok(MenuAction::Exit),
        other => Err(LibraryError::InvalidMenuSelection(other.to_string())),
    }
}

/// Parses a positive Book ID (`>= 1`), rejecting zero, negative numbers, and non-numeric input.
fn parse_book_id(raw: &str) -> Result<u32, LibraryError> {
    let trimmed = raw.trim();
    match trimmed.parse::<u32>() {
        Ok(id) if id > 0 => Ok(id),
        _ => Err(LibraryError::InvalidBookId(trimmed.to_string())),
    }
}

/// Runs the interactive menu loop until the user chooses Exit or stdin reaches EOF.
pub fn run(inventory: &mut Inventory) {
    println!("============================================================");
    println!("        Library Inventory Management System (Rust)          ");
    println!("============================================================");

    loop {
        print_menu();

        let Some(choice) = read_input("Enter your choice (1-8): ") else {
            println!("\nInput stream closed. Exiting application.");
            break;
        };

        match parse_menu_action(&choice) {
            Ok(MenuAction::AddBook) => handle_add_book(inventory),
            Ok(MenuAction::DisplayAll) => handle_display_all(inventory),
            Ok(MenuAction::SearchBook) => handle_search_book(inventory),
            Ok(MenuAction::UpdateBook) => handle_update_book(inventory),
            Ok(MenuAction::IssueBook) => handle_issue_book(inventory),
            Ok(MenuAction::ReturnBook) => handle_return_book(inventory),
            Ok(MenuAction::RemoveBook) => handle_remove_book(inventory),
            Ok(MenuAction::Exit) => {
                println!("Exiting Library Inventory Management System. Goodbye!");
                break;
            }
            Err(err) => println!("Error: {err}"),
        }
    }
}

fn print_menu() {
    println!();
    println!("------------------------ Main Menu -------------------------");
    println!("1. Add New Book");
    println!("2. Display All Books");
    println!("3. Search Book");
    println!("4. Update Book Details");
    println!("5. Issue Book");
    println!("6. Return Book");
    println!("7. Remove Book");
    println!("8. Exit");
    println!("------------------------------------------------------------");
}

/// Reads a line from stdin, trims whitespace, and returns `None` on EOF or read error.
fn read_input(prompt: &str) -> Option<String> {
    print!("{prompt}");
    if io::stdout().flush().is_err() {
        return None;
    }

    let mut buffer = String::new();
    match io::stdin().read_line(&mut buffer) {
        Ok(0) => None,
        Ok(_) => Some(buffer.trim().to_string()),
        Err(err) => {
            println!("Error reading input: {err}");
            None
        }
    }
}

fn prompt_book_id(prompt: &str) -> Option<Result<u32, LibraryError>> {
    read_input(prompt).map(|raw| parse_book_id(&raw))
}

/// Renders a formatted table for any iterator of borrowed `&Book` references.
fn print_books<'a>(books: impl ExactSizeIterator<Item = &'a Book>, footer_label: &str) {
    let count = books.len();
    println!(
        "\n{:<6} | {:<28} | {:<22} | {:<14} | {:<11}",
        "ID", "Title", "Author", "Category", "Status"
    );
    println!("{}", "-".repeat(93));
    for book in books {
        println!(
            "{:<6} | {:<28} | {:<22} | {:<14} | {:<11}",
            book.id(),
            book.title(),
            book.author(),
            book.category(),
            book.status()
        );
    }
    println!("{footer_label}: {count}");
}

fn handle_add_book(inventory: &mut Inventory) {
    println!("\n--- Add New Book ---");

    let id = match prompt_book_id("Enter Book ID: ") {
        Some(Ok(id)) => id,
        Some(Err(err)) => {
            println!("Error: {err}");
            return;
        }
        None => return,
    };

    let Some(title) = read_input("Enter Book Title: ") else {
        return;
    };

    let Some(author) = read_input("Enter Author Name: ") else {
        return;
    };

    let Some(category) = read_input("Enter Category: ") else {
        return;
    };

    let Some(status_input) = read_input("Select Status (1: Available [default], 2: Maintenance): ")
    else {
        return;
    };

    let status = match status_input.as_str() {
        "" | "1" => BookStatus::Available,
        "2" => BookStatus::Maintenance,
        other => {
            println!("Invalid status option '{other}'. Defaulting status to Available.");
            BookStatus::Available
        }
    };

    match inventory.add_book(id, &title, &author, &category, status) {
        Ok(()) => println!("Book with ID {id} added successfully."),
        Err(err) => println!("Error: {err}"),
    }
}

fn handle_display_all(inventory: &Inventory) {
    println!("\n--- All Books in Inventory ---");
    let books = inventory.all_books();
    if books.is_empty() {
        println!("The library inventory is currently empty.");
    } else {
        print_books(books.iter(), "Total books");
    }
}

fn handle_search_book(inventory: &Inventory) {
    println!("\n--- Search Book ---");
    println!("1. Search by Book ID");
    println!("2. Search by Title");

    let Some(option) = read_input("Choose search method (1-2): ") else {
        return;
    };

    match option.as_str() {
        "1" => {
            let id = match prompt_book_id("Enter Book ID to search: ") {
                Some(Ok(id)) => id,
                Some(Err(err)) => {
                    println!("Error: {err}");
                    return;
                }
                None => return,
            };

            match inventory.find_by_id(id) {
                Some(book) => {
                    println!("\nBook found:");
                    println!("{book}");
                }
                None => println!("Error: {}", LibraryError::BookNotFound(id)),
            }
        }
        "2" => {
            let Some(query) = read_input("Enter Book Title (case-insensitive): ") else {
                return;
            };

            let results = inventory.search_by_title(&query);
            if results.is_empty() {
                println!("No books found matching title '{query}'.");
            } else {
                print_books(results.into_iter(), "Matches found");
            }
        }
        other => {
            println!("Invalid search option '{other}'. Please choose 1 or 2.");
        }
    }
}

fn handle_update_book(inventory: &mut Inventory) {
    println!("\n--- Update Book Details ---");

    let id = match prompt_book_id("Enter Book ID to update: ") {
        Some(Ok(id)) => id,
        Some(Err(err)) => {
            println!("Error: {err}");
            return;
        }
        None => return,
    };

    if let Some(book) = inventory.find_by_id(id) {
        println!("Current details:\n{book}");
    } else {
        println!("Error: {}", LibraryError::BookNotFound(id));
        return;
    }

    println!("\nWhat would you like to update?");
    println!("1. Update Title");
    println!("2. Update Author");
    println!("3. Update Category");
    println!("4. Update All Fields");

    let Some(choice) = read_input("Select field to update (1-4): ") else {
        return;
    };

    let result = match choice.as_str() {
        "1" => {
            let Some(new_title) = read_input("Enter new title: ") else {
                return;
            };
            inventory.update_book(id, Some(&new_title), None, None)
        }
        "2" => {
            let Some(new_author) = read_input("Enter new author: ") else {
                return;
            };
            inventory.update_book(id, None, Some(&new_author), None)
        }
        "3" => {
            let Some(new_category) = read_input("Enter new category: ") else {
                return;
            };
            inventory.update_book(id, None, None, Some(&new_category))
        }
        "4" => {
            let Some(new_title) = read_input("Enter new title: ") else {
                return;
            };
            let Some(new_author) = read_input("Enter new author: ") else {
                return;
            };
            let Some(new_category) = read_input("Enter new category: ") else {
                return;
            };
            inventory.update_book(id, Some(&new_title), Some(&new_author), Some(&new_category))
        }
        other => {
            println!("Invalid update option '{other}'. Please choose 1-4.");
            return;
        }
    };

    match result {
        Ok(updated_book) => {
            println!("Book updated successfully:");
            println!("{updated_book}");
        }
        Err(err) => println!("Error: {err}"),
    }
}

fn handle_issue_book(inventory: &mut Inventory) {
    println!("\n--- Issue Book ---");

    let id = match prompt_book_id("Enter Book ID to issue: ") {
        Some(Ok(id)) => id,
        Some(Err(err)) => {
            println!("Error: {err}");
            return;
        }
        None => return,
    };

    match inventory.issue_book(id) {
        Ok(()) => println!("Book with ID {id} has been issued."),
        Err(err) => println!("Error: {err}"),
    }
}

fn handle_return_book(inventory: &mut Inventory) {
    println!("\n--- Return Book ---");

    let id = match prompt_book_id("Enter Book ID to return: ") {
        Some(Ok(id)) => id,
        Some(Err(err)) => {
            println!("Error: {err}");
            return;
        }
        None => return,
    };

    match inventory.return_book(id) {
        Ok(()) => println!("Book with ID {id} has been returned and is now Available."),
        Err(err) => println!("Error: {err}"),
    }
}

fn handle_remove_book(inventory: &mut Inventory) {
    println!("\n--- Remove Book ---");

    let id = match prompt_book_id("Enter Book ID to remove: ") {
        Some(Ok(id)) => id,
        Some(Err(err)) => {
            println!("Error: {err}");
            return;
        }
        None => return,
    };

    match inventory.remove_book(id) {
        Ok(removed_book) => {
            println!(
                "Removed book '{}' (ID: {}) from the inventory.",
                removed_book.title(),
                removed_book.id()
            );
        }
        Err(err) => println!("Error: {err}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_book_id_valid() {
        assert_eq!(parse_book_id("101"), Ok(101));
        assert_eq!(parse_book_id("  42  "), Ok(42));
    }

    #[test]
    fn test_parse_book_id_invalid() {
        assert_eq!(
            parse_book_id("0"),
            Err(LibraryError::InvalidBookId("0".to_string()))
        );
        assert_eq!(
            parse_book_id("-5"),
            Err(LibraryError::InvalidBookId("-5".to_string()))
        );
        assert_eq!(
            parse_book_id("abc"),
            Err(LibraryError::InvalidBookId("abc".to_string()))
        );
        assert_eq!(
            parse_book_id("   "),
            Err(LibraryError::InvalidBookId(String::new()))
        );
    }

    #[test]
    fn test_parse_menu_action_valid() {
        assert_eq!(parse_menu_action("1"), Ok(MenuAction::AddBook));
        assert_eq!(parse_menu_action("2"), Ok(MenuAction::DisplayAll));
        assert_eq!(parse_menu_action("3"), Ok(MenuAction::SearchBook));
        assert_eq!(parse_menu_action("4"), Ok(MenuAction::UpdateBook));
        assert_eq!(parse_menu_action("5"), Ok(MenuAction::IssueBook));
        assert_eq!(parse_menu_action("6"), Ok(MenuAction::ReturnBook));
        assert_eq!(parse_menu_action("7"), Ok(MenuAction::RemoveBook));
        assert_eq!(parse_menu_action(" 8 "), Ok(MenuAction::Exit));
    }

    #[test]
    fn test_parse_menu_action_invalid() {
        assert_eq!(
            parse_menu_action("0"),
            Err(LibraryError::InvalidMenuSelection("0".to_string()))
        );
        assert_eq!(
            parse_menu_action("9"),
            Err(LibraryError::InvalidMenuSelection("9".to_string()))
        );
        assert_eq!(
            parse_menu_action("exit"),
            Err(LibraryError::InvalidMenuSelection("exit".to_string()))
        );
        assert_eq!(
            parse_menu_action(""),
            Err(LibraryError::InvalidMenuSelection(String::new()))
        );
    }
}
