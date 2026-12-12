# Library Inventory Management System

A menu-driven Rust command-line application for maintaining a library's book inventory. It supports adding, displaying, searching by ID or title, updating, issuing, returning, and removing books.

## Requirements

- Rust and Cargo (Rust 1.85 or newer for the 2024 edition)

## Build and run

From the project directory:

```powershell
cargo build
cargo run
```

Run the unit tests with:

```powershell
cargo test
```

## Data and behavior

Book records are kept in a `Vec<Book>` in memory and are not saved after the program exits. New books start with `Available` status. Books in `Maintenance` cannot be issued; they may be removed, while issued books cannot be removed. Title searches are case-insensitive substring matches. During updates, leave a field blank to keep its current value.

Removing a book uses `Vec::remove`, which moves the `Book` value out of the collection and shifts later elements. The removal method returns ownership of that book to its caller; the command-line interface does not retain it, so it is dropped after reporting success.

## Known limitations

- Inventory is temporary and is not persisted to a file or database.
- The application does not provide a menu action for changing a book's status to `Maintenance`.
- This is a single-user, single-process application.
