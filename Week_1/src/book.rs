use std::fmt;

use crate::errors::LibraryError;

/// Represents the current availability state of a book in the library.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookStatus {
    Available,
    Issued,
    Maintenance,
}

impl fmt::Display for BookStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Available => write!(f, "Available"),
            Self::Issued => write!(f, "Issued"),
            Self::Maintenance => write!(f, "Maintenance"),
        }
    }
}

/// Represents a single book record in the library inventory.
///
/// Fields are private so all domain invariants (positive ID, non-empty strings,
/// and valid status transitions) are enforced through `Book` methods.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Book {
    id: u32,
    title: String,
    author: String,
    category: String,
    status: BookStatus,
}

impl Book {
    /// Creates a new validated `Book` instance from borrowed string slices.
    pub fn new(
        id: u32,
        title: &str,
        author: &str,
        category: &str,
        status: BookStatus,
    ) -> Result<Self, LibraryError> {
        if id == 0 {
            return Err(LibraryError::InvalidBookId(id.to_string()));
        }

        let trimmed_title = title.trim();
        if trimmed_title.is_empty() {
            return Err(LibraryError::EmptyTitle);
        }

        let trimmed_author = author.trim();
        if trimmed_author.is_empty() {
            return Err(LibraryError::EmptyAuthor);
        }

        let trimmed_category = category.trim();
        if trimmed_category.is_empty() {
            return Err(LibraryError::EmptyCategory);
        }

        Ok(Self {
            id,
            title: trimmed_title.to_string(),
            author: trimmed_author.to_string(),
            category: trimmed_category.to_string(),
            status,
        })
    }

    pub const fn id(&self) -> u32 {
        self.id
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn author(&self) -> &str {
        &self.author
    }

    pub fn category(&self) -> &str {
        &self.category
    }

    pub const fn status(&self) -> BookStatus {
        self.status
    }

    /// Updates the book's title after ensuring it is non-empty.
    pub fn update_title(&mut self, new_title: &str) -> Result<(), LibraryError> {
        let trimmed = new_title.trim();
        if trimmed.is_empty() {
            return Err(LibraryError::EmptyTitle);
        }
        self.title.clear();
        self.title.push_str(trimmed);
        Ok(())
    }

    /// Updates the book's author after ensuring it is non-empty.
    pub fn update_author(&mut self, new_author: &str) -> Result<(), LibraryError> {
        let trimmed = new_author.trim();
        if trimmed.is_empty() {
            return Err(LibraryError::EmptyAuthor);
        }
        self.author.clear();
        self.author.push_str(trimmed);
        Ok(())
    }

    /// Updates the book's category after ensuring it is non-empty.
    pub fn update_category(&mut self, new_category: &str) -> Result<(), LibraryError> {
        let trimmed = new_category.trim();
        if trimmed.is_empty() {
            return Err(LibraryError::EmptyCategory);
        }
        self.category.clear();
        self.category.push_str(trimmed);
        Ok(())
    }

    /// Issues the book if and only if its current status is `Available`.
    pub fn issue(&mut self) -> Result<(), LibraryError> {
        match self.status {
            BookStatus::Available => {
                self.status = BookStatus::Issued;
                Ok(())
            }
            BookStatus::Issued => Err(LibraryError::BookAlreadyIssued(self.id)),
            BookStatus::Maintenance => Err(LibraryError::BookUnderMaintenance(self.id)),
        }
    }

    /// Returns the book if and only if its current status is `Issued`.
    pub fn return_book(&mut self) -> Result<(), LibraryError> {
        match self.status {
            BookStatus::Issued => {
                self.status = BookStatus::Available;
                Ok(())
            }
            BookStatus::Available | BookStatus::Maintenance => {
                Err(LibraryError::BookNotIssued(self.id))
            }
        }
    }

    /// Returns `true` when the book is eligible for removal from the inventory.
    pub const fn is_removable(&self) -> bool {
        !matches!(self.status, BookStatus::Issued)
    }
}

impl fmt::Display for Book {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "ID: {:<4} | Title: {:<26} | Author: {:<22} | Category: {:<13} | Status: {}",
            self.id, self.title, self.author, self.category, self.status
        )
    }
}
