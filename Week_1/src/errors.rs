use std::fmt;

/// Custom error type representing all recoverable errors in the library inventory system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LibraryError {
    DuplicateBookId(u32),
    EmptyTitle,
    EmptyAuthor,
    EmptyCategory,
    BookNotFound(u32),
    BookAlreadyIssued(u32),
    BookUnderMaintenance(u32),
    BookNotIssued(u32),
    CannotRemoveIssuedBook(u32),
    InvalidBookId(String),
    InvalidMenuSelection(String),
}

impl fmt::Display for LibraryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateBookId(id) => {
                write!(f, "Book with ID {id} already exists in the inventory.")
            }
            Self::EmptyTitle => write!(f, "Book title cannot be empty."),
            Self::EmptyAuthor => write!(f, "Author name cannot be empty."),
            Self::EmptyCategory => write!(f, "Book category cannot be empty."),
            Self::BookNotFound(id) => {
                write!(f, "No book found with ID {id}.")
            }
            Self::BookAlreadyIssued(id) => {
                write!(f, "Book with ID {id} is already issued.")
            }
            Self::BookUnderMaintenance(id) => {
                write!(
                    f,
                    "Book with ID {id} is currently under maintenance and cannot be issued."
                )
            }
            Self::BookNotIssued(id) => {
                write!(
                    f,
                    "Book with ID {id} is not currently issued and cannot be returned."
                )
            }
            Self::CannotRemoveIssuedBook(id) => {
                write!(
                    f,
                    "Book with ID {id} is currently issued and cannot be removed."
                )
            }
            Self::InvalidBookId(input) => {
                write!(
                    f,
                    "Invalid Book ID '{input}'. Please enter a valid positive whole number."
                )
            }
            Self::InvalidMenuSelection(input) => {
                write!(
                    f,
                    "Invalid menu selection '{input}'. Please choose an option between 1 and 8."
                )
            }
        }
    }
}

impl std::error::Error for LibraryError {}
