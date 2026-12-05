# Library Inventory Management System

A menu-driven command-line application written in Rust using Week 1 concepts: structs, enums, `impl` blocks, `Vec`, `Option`, `Result`, ownership and borrowing.

## Features

- Add books, rejecting duplicate IDs and empty titles or authors.
- Display all books.
- Search by ID or by title (partial, case-insensitive).
- Update title, author or category.
- Issue and return books with status validation.
- Remove books only when Available or Maintenance.
- Invalid IDs, menu choices and operation errors are reported without crashing.
- Starts with the five sample records from the assignment (IDs 102 and 103 are Issued).

## Requirements

- Rust toolchain with Cargo. No external dependencies.

## Build and run

    cargo run

## Test

    cargo test

## Ownership note

Books are stored in a `Vec<Book>`. Display and search functions borrow the books through `&[Book]`, and issue, return and update borrow them mutably. When `Vec::remove` is called, the `Book` is moved out of the vector and returned to the caller. The vector no longer owns it, and it is dropped when the caller's variable goes out of scope.

## Known limitations

- Data is held in memory and resets to the sample records on every start.
- Single-user application with no file or database persistence.
- Book IDs are unsigned 32-bit integers greater than zero.