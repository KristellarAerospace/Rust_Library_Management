# Library Inventory Management System (Rust – Week 1 Assignment B)

## 1. Project Overview

A menu-driven Command-Line Interface (CLI) application written in Rust for managing a library's book inventory. The application models books and availability states using Rust's type system, stores records in an owned `Vec<Book>`, enforces domain invariants through encapsulated methods, and handles all recoverable errors gracefully without panicking.

## 2. Features

- **Add New Book**: Adds a book with a unique positive `u32` ID (`>= 1`), non-empty title, author, category, and initial status (`Available` or `Maintenance`). Rejects duplicate IDs, ID `0`, and empty/whitespace-only fields.
- **Display All Books**: Renders all books in a formatted table using immutable slice borrows (`&[Book]`).
- **Search Book**:
  - Search by exact Book ID (`Option<&Book>`).
  - Search by Title with case-insensitive partial matching (`Vec<&Book>`).
- **Update Book Details**: Update title, author, category, or all three fields atomically. Record existence is checked first, and invalid updates never partially mutate a book.
- **Issue Book**: Transitions a book's status from `Available` to `Issued`, rejecting books that are already `Issued` or under `Maintenance`.
- **Return Book**: Transitions a book's status from `Issued` back to `Available`, rejecting books that are not currently `Issued`.
- **Remove Book**: Removes `Available` and `Maintenance` books by ID while blocking removal of `Issued` books.
- **Preloaded Sample Data**: Initializes on startup with five book records (IDs `101`–`105`).
- **Graceful Exit**: Cleanly exits via menu option `8` or EOF without crashing on invalid menu selections.

## 3. Project Architecture

```text
Week_1/
├── Cargo.toml
├── README.md
└── src/
    ├── main.rs        # Application entry point and sample data initialization
    ├── book.rs        # Encapsulated Book struct, BookStatus enum, Display impls, state methods
    ├── inventory.rs   # Inventory (Vec<Book>) business logic and unit test suite
    ├── errors.rs      # Custom LibraryError enum with Display and std::error::Error impls
    └── menu.rs        # Interactive CLI menu, MenuAction/ID parsing, and table rendering
```

## 4. Installation Instructions

### Prerequisites

- **Rust Toolchain** (`rustc` and `cargo`, edition 2021 or newer). Install via [rustup](https://rustup.rs/).

```bash
rustc --version
cargo --version
```

### Setup

```bash
git clone https://github.com/KristellarAerospace/Rust_Library_Management.git
cd Rust_Library_Management/Week_1
```

## 5. Build and Run Instructions

Format check, static analysis, and build:

```bash
cargo fmt --check
cargo clippy --all-targets -- -W clippy::all -W clippy::pedantic
cargo check
cargo build
```

Run the interactive CLI application:

```bash
cargo run
```

## 6. Testing Instructions

Run the complete unit test suite:

```bash
cargo test
```

The test suite includes **30 deterministic unit tests** across `src/inventory.rs` (26 business-logic tests) and `src/menu.rs` (4 input-parsing tests), verifying both happy paths and exact `LibraryError` variants.

## 7. Sample Application Usage

```text
============================================================
        Library Inventory Management System (Rust)
============================================================

------------------------ Main Menu -------------------------
1. Add New Book
2. Display All Books
3. Search Book
4. Update Book Details
5. Issue Book
6. Return Book
7. Remove Book
8. Exit
------------------------------------------------------------
Enter your choice (1-8): 2

--- All Books in Inventory ---

ID     | Title                        | Author                 | Category       | Status
---------------------------------------------------------------------------------------------
101    | Rust Programming             | Steve Klabnik          | Programming    | Available
102    | Clean Code                   | Robert Martin          | Software       | Issued
103    | The Pragmatic Programmer     | David Thomas           | Technology     | Issued
104    | Java Complete Reference      | Herbert Schildt        | Programming    | Available
105    | Database Systems             | Abraham Silberschatz   | Database       | Available
Total books: 5

Enter your choice (1-8): 5

--- Issue Book ---
Enter Book ID to issue: 101
Book with ID 101 has been issued.

Enter your choice (1-8): 7

--- Remove Book ---
Enter Book ID to remove: 101
Error: Book with ID 101 is currently issued and cannot be removed.

Enter your choice (1-8): 8
Exiting Library Inventory Management System. Goodbye!
```

## 8. Rust Concepts Demonstrated

- **Encapsulated Structs & `impl` Blocks**: `Book` keeps all fields private and enforces invariants through `Book::new`, getters (`id`, `title`, `author`, `category`, `status`), and controlled mutators (`update_title`, `update_author`, `update_category`, `issue`, `return_book`).
- **Enums & Exhaustive Pattern Matching**: `BookStatus`, `LibraryError`, and `MenuAction`.
- **Ownership & Borrowing**: Zero unnecessary clones or pass-by-value `String` allocations; APIs accept `&str` and `Option<&str>`, return `&[Book]`, `Option<&Book>`, `Vec<&Book>`, and `Option<&mut Book>`.
- **Collections & Iterators**: `Vec<Book>` with `iter`, `iter_mut`, `find`, `filter`, `position`, and `any`.
- **Error Handling**: `Option<T>`, `Result<T, LibraryError>`, the `?` propagation operator, and zero `unwrap()`/`expect()` calls in application code.
- **Traits**: `std::fmt::Display`, `std::error::Error`, `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, and `Default`.

## 9. Ownership Explanation

- **Single Owner (`Inventory` -> `Vec<Book>` -> `Book`)**: `Inventory` owns a `Vec<Book>`, which owns every `Book` record and its heap-allocated `String` fields (`title`, `author`, `category`).
- **Adding a Book**: `Inventory::add_book` accepts borrowed `&str` slices so callers do not needlessly allocate before validation. Once validated inside `Book::new`, the newly constructed `Book` is moved into `self.books.push(book)`, transferring ownership to the `Vec<Book>`.
- **Removing a Book**: `Inventory::remove_book` calls `self.books.remove(index)`:
  1. Ownership of the `Book` moves **out** of the `Vec<Book>` and is returned to the caller as `Ok(Book)`.
  2. Subsequent elements in the `Vec` shift left by one to maintain contiguous storage (`len` decreases by 1; allocated capacity remains until dropped).
  3. When the caller (such as `handle_remove_book` in `src/menu.rs`) finishes using the returned `Book` and it goes out of scope, Rust automatically runs `Drop` on the `Book`, freeing the heap buffers of its `title`, `author`, and `category` `String`s with zero memory leaks.

## 10. Borrowing Explanation

- **Immutable Borrows for Reading (`&[Book]`, `Option<&Book>`, `Vec<&Book>`)**:
  - `all_books(&self) -> &[Book]` exposes a read-only slice so the CLI can render the table without copying records.
  - `find_by_id(&self, id: u32) -> Option<&Book>` and `search_by_title(&self, query: &str) -> Vec<&Book>` return immutable references pointing directly into `self.books`, avoiding cloning `Book` structs.
- **Mutable Borrows for In-Place Mutation (`Option<&mut Book>`)**:
  - `find_by_id_mut(&mut self, id: u32) -> Option<&mut Book>` grants exclusive mutable access to a single record so `update_book`, `issue_book`, and `return_book` can modify fields in place without removing or cloning the `Book`.
  - Rust's borrow checker enforces at compile time that no immutable references to `self.books` can coexist with this mutable borrow, preventing iterator invalidation and data races.

## 11. `Option` vs `Result` Explanation

- **`Option<T>`** represents the normal, expected absence of a value: `find_by_id` and `find_by_id_mut` return `Option<&Book>` / `Option<&mut Book>` because a lookup not finding a matching ID is a valid outcome, not an exceptional failure.
- **`Result<T, LibraryError>`** represents an operation that can fail for one of several distinct domain reasons (such as `DuplicateBookId`, `EmptyTitle`, `BookAlreadyIssued`, `BookUnderMaintenance`, `BookNotIssued`, or `CannotRemoveIssuedBook`).
- **Error Propagation**: Inside `Inventory`, `Option` values from `find_by_id_mut` are converted into `Result` using `.ok_or(LibraryError::BookNotFound(id))?`, and validation errors from `Book::new` or `Book::update_*` propagate directly to the caller via the `?` operator. The CLI layer handles every `Err(err)` by printing `err` via its `Display` implementation.

## 12. Enum and Pattern Matching Explanation

- **`BookStatus` Enum**: Models the finite set of valid states (`Available`, `Issued`, `Maintenance`) directly in the type system so invalid states cannot be represented.
- **Exhaustive `match` for State Transitions**:
  - `Book::issue(&mut self)` matches on `self.status`: `Available` transitions to `Issued`, `Issued` returns `Err(LibraryError::BookAlreadyIssued(self.id))`, and `Maintenance` returns `Err(LibraryError::BookUnderMaintenance(self.id))`.
  - `Book::return_book(&mut self)` transitions `Issued` to `Available`, while `Available | Maintenance` returns `Err(LibraryError::BookNotIssued(self.id))`.
  - Because Rust requires exhaustive `match` arms, adding a new `BookStatus` variant in the future would trigger compile-time errors wherever transitions must be updated.

## 13. Practical Examination Reference Guide

| Topic | How This Implementation Demonstrates It |
|---|---|
| 1. Ownership transfer on add | `Book::new` creates an owned `Book` from validated `&str` slices; `self.books.push(book)` moves ownership into `Vec<Book>`. |
| 2. Removal from `Vec<Book>` | `self.books.remove(index)` moves the `Book` out, shifts trailing elements left, and drops the returned `Book` (freeing its `String` heap buffers) when it leaves scope. |
| 3. `&Book` vs `Book` for search | `find_by_id` returns `Option<&Book>` and `search_by_title` returns `Vec<&Book>` so records stay owned by `Inventory` with zero cloning. |
| 4. `&mut Book` for updates | `find_by_id_mut` returns `Option<&mut Book>` so `update_book`, `issue_book`, and `return_book` mutate records in place under Rust's exclusive-borrow guarantee. |
| 5. `Option` for missing records | `find_by_id` returns `None` when an ID does not exist—cleanly representing absence without panicking or allocating an error. |
| 6. `Result` for fallible operations | `add_book`, `update_book`, `issue_book`, `return_book`, and `remove_book` return `Result<_, LibraryError>` with specific failure reasons. |
| 7. Enums for book status | `BookStatus` (`Available`, `Issued`, `Maintenance`) encodes valid states as a `Copy` enum with `Display`. |
| 8. Pattern matching transitions | `Book::issue` and `Book::return_book` use exhaustive `match self.status` arms to enforce legal state transitions. |
| 9. Custom error propagation | `LibraryError` implements `Display` and `std::error::Error`; `?` and `.ok_or(...)` propagate errors cleanly up to `menu.rs`. |
| 10. Unit testing business logic | 30 deterministic unit tests in `inventory.rs` and `menu.rs` assert exact `Ok`/`Err(LibraryError::...)` outcomes, atomic rollback, and input validation independently of stdin/stdout. |

## 14. Known Limitations

- **In-memory storage only**: Changes are not persisted to disk; restarting the application resets the inventory to the five initial sample records.
- **Single-user CLI**: Designed as a single-threaded interactive terminal application without concurrency or network storage.
- **No transition to `Maintenance` via menu**: Books can be created with `Available` or `Maintenance` status, and transition between `Available` and `Issued`; there is no separate menu option to move an existing book into `Maintenance`.
