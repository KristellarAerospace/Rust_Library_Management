//! The data model: a book and its status.

use std::fmt;

use crate::error::LibraryError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookStatus {
    Available,
    Issued,
    Maintenance,
}

impl fmt::Display for BookStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Available => "Available",
            Self::Issued => "Issued",
            Self::Maintenance => "Maintenance",
        };
        f.pad(name)
    }
}

/// Fields are private so that a `Book` can never be put into an invalid state
/// from outside this module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Book {
    id: u32,
    title: String,
    author: String,
    category: String,
    status: BookStatus,
}

/// Requested changes to a book. `None` means "keep the current value".
#[derive(Debug, Default)]
pub struct BookUpdate {
    pub title: Option<String>,
    pub author: Option<String>,
    pub category: Option<String>,
}

/// Trims `value` and rejects it with `error` if nothing is left.
fn required(value: &str, error: LibraryError) -> Result<String, LibraryError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        Err(error)
    } else {
        Ok(trimmed.to_string())
    }
}

impl Book {
    /// Creates a validated book. The strings are only borrowed; the book
    /// stores its own trimmed copies.
    pub fn new(
        id: u32,
        title: &str,
        author: &str,
        category: &str,
        status: BookStatus,
    ) -> Result<Self, LibraryError> {
        Ok(Self {
            id,
            title: required(title, LibraryError::EmptyTitle)?,
            author: required(author, LibraryError::EmptyAuthor)?,
            category: category.trim().to_string(),
            status,
        })
    }

    pub fn id(&self) -> u32 {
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

    pub fn status(&self) -> BookStatus {
        self.status
    }

    /// Case-insensitive partial match on the title.
    pub fn title_contains(&self, query: &str) -> bool {
        self.title.to_lowercase().contains(&query.to_lowercase())
    }

    /// Applies all the changes, or none of them if any value is invalid.
    pub fn update(&mut self, changes: BookUpdate) -> Result<(), LibraryError> {
        let title = changes
            .title
            .map(|t| required(&t, LibraryError::EmptyTitle))
            .transpose()?;
        let author = changes
            .author
            .map(|a| required(&a, LibraryError::EmptyAuthor))
            .transpose()?;

        if let Some(title) = title {
            self.title = title;
        }
        if let Some(author) = author {
            self.author = author;
        }
        if let Some(category) = changes.category {
            self.category = category.trim().to_string();
        }
        Ok(())
    }

    pub fn issue(&mut self) -> Result<(), LibraryError> {
        match self.status {
            BookStatus::Available => {
                self.status = BookStatus::Issued;
                Ok(())
            }
            BookStatus::Issued => Err(LibraryError::AlreadyIssued(self.id)),
            BookStatus::Maintenance => Err(LibraryError::UnderMaintenance(self.id)),
        }
    }

    pub fn return_book(&mut self) -> Result<(), LibraryError> {
        match self.status {
            BookStatus::Issued => {
                self.status = BookStatus::Available;
                Ok(())
            }
            BookStatus::Available | BookStatus::Maintenance => {
                Err(LibraryError::NotIssued(self.id))
            }
        }
    }
}

impl fmt::Display for Book {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "ID: {} | Title: {} | Author: {} | Category: {} | Status: {}",
            self.id, self.title, self.author, self.category, self.status
        )
    }
}
