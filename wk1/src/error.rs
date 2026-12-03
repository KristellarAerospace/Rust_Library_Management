//! Every way a library operation can fail.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LibraryError {
    DuplicateId(u32),
    EmptyTitle,
    EmptyAuthor,
    InvalidId(String),
    NotFound(u32),
    AlreadyIssued(u32),
    UnderMaintenance(u32),
    NotIssued(u32),
    CannotRemoveIssued(u32),
}

impl fmt::Display for LibraryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateId(id) => write!(f, "A book with ID {id} already exists."),
            Self::EmptyTitle => write!(f, "Book title cannot be empty."),
            Self::EmptyAuthor => write!(f, "Author name cannot be empty."),
            Self::InvalidId(input) => {
                write!(
                    f,
                    "Invalid Book ID '{input}'. Enter a whole number from 0 to {}.",
                    u32::MAX
                )
            }
            Self::NotFound(id) => write!(f, "No book found with ID {id}."),
            Self::AlreadyIssued(id) => write!(f, "Book {id} is already issued."),
            Self::UnderMaintenance(id) => {
                write!(f, "Book {id} is under maintenance and cannot be issued.")
            }
            Self::NotIssued(id) => write!(f, "Book {id} is not issued, so it cannot be returned."),
            Self::CannotRemoveIssued(id) => {
                write!(f, "Book {id} is currently issued and cannot be removed.")
            }
        }
    }
}

impl std::error::Error for LibraryError {}
