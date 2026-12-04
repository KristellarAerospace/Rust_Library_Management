# Week1 Library Management System

## Project Description

This project is a command-line library management application written in Rust. It uses an in-memory vector to store books and provides menu options to:

- Add a book
- Display all books
- Search for a book by ID or title
- Update book details
- Issue a book
- Return a book
- Remove a book
- Exit the application


## Requirements

- Rust toolchain
- Cargo

Verify that Rust is available:

```powershell
rustc --version
cargo --version
```

## Build Instructions

Open a terminal in the project directory:

```powershell
cd "C:\Users\....."
cargo build
```



## Run Instructions

Run the application from the project directory:

```powershell
cargo run
```

Choose an action by entering a menu number and follow the prompts displayed in the terminal.

## Testing

Run the complete Cargo test suite with:

```powershell
cargo test
```

Unit tests should be placed in Rust `#[test]` functions. The submission should contain at least eight passing unit tests covering the library operations and validation behavior.



## Known Limitations

- Book records are stored only in memory and are lost when the application exits.
- There is no database or file-based persistence.
- The application uses a text-based terminal interface.
- There is no authentication or role-based access control.
- The system does not track due dates, borrowers, fines, or borrowing history.
- Automated unit tests are not currently part of the source implementation.
