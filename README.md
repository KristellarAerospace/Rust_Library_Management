# Library Inventory System

A command-line Library Inventory System written in Rust (`edition = "2024"`) with no external crate dependencies.

## Features

The interactive CLI menu provides the following operations:

1. **Add New Book** — Add a book with a unique positive `u32` ID, non-empty title, non-empty author, and category (created with `Available` status).
2. **Display All Books** — Print all books in the inventory with ID, title, author, category, and status (`Available`, `Issued`, or `Maintenance`).
3. **Search Book** — Look up a book by exact ID or by case-insensitive partial title match.
4. **Update Book Details** — Update a book's title, author, or category by ID.
5. **Issue Book** — Issue an `Available` book (changes status to `Issued`; rejects books already `Issued` or in `Maintenance`).
6. **Return Book** — Return an `Issued` book (changes status back to `Available`; rejects books that are `Available` or in `Maintenance`).
7. **Remove Book** — Remove a book by ID (permitted when `Available` or in `Maintenance`; blocked if `Issued`).
8. **Exit** — Quit the application.

## Preloaded Sample Data

On startup, the inventory is initialized in memory with five sample books (IDs `101`–`105`):

| ID | Title | Author | Category | Initial Status |
| :--- | :--- | :--- | :--- | :--- |
| 101 | Rust Programming | Steve Klabnik | Programming | Available |
| 102 | Clean Code | Robert Martin | Software | Issued |
| 103 | The Pragmatic Programmer | David Thomas | Technology | Issued |
| 104 | Java Complete Reference | Herbert Schildt | Programming | Available |
| 105 | Database Systems | Abraham Silberschatz | Database | Available |

> Note: Inventory state is stored in memory (`Vec<Book>`), so changes are not persisted across runs.

## Getting Started

### Prerequisites

- [Rust and Cargo](https://www.rust-lang.org/tools/install) (with support for Rust 2024 edition)

### Run the Application

```sh
cargo run
```

### Type-Check

```sh
cargo check
```

### Run Unit Tests

The test suite in `src/main.rs` covers adding books, duplicate ID and empty title validation, searching by ID, and issuing/returning books:

```sh
cargo test
```

## Project Structure

```text
library_inventory/
├── Cargo.lock
├── Cargo.toml
├── README.md
└── src/
    └── main.rs
```
