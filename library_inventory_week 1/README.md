# Library Inventory Management System

A  Rust command-line project for managing library books.

## Features

- Add a book and prevent duplicate IDs.
- Display all books.
- Search by book ID or title.
- Update a book's title, author, or category.
- Issue and return books.
- Remove books, except books that are currently issued.
- Handle invalid input and other errors without intentionally crashing.
- Includes unit tests.

The five sample books from the Week 1 assignment are loaded when the program starts.

## Requirements

Install Rust and Cargo from https://www.rust-lang.org/tools/install.

## Run the project

Open a terminal in this folder and run:

```bash
cargo run
```

## Run unit tests

```bash
cargo test
```

