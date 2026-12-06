# Week 1 – Library Inventory Management System

A menu-driven CLI in Rust for a librarian to add, display, search, update, issue, return and remove books. It starts with the five sample records from the assignment sheet.

## Build and run

```bash
cargo run            # start the menu
cargo test           # 11 unit tests
cargo clippy --all-targets -- -D warnings
```

## Design

- `BookStatus`: `Available`, `Issued`, `Maintenance`.
- `Book`: private fields, and the only way to build one is `Book::new`, which trims the input and rejects a blank title or author. An invalid book cannot exist.
- `Library`: wraps a `BTreeMap<u32, Book>`. Lookup, insert and remove by ID are O(log n), a duplicate ID is caught by the map key, and "display all" comes out sorted by ID with no extra work.
- `LibError`: one enum for every failure (duplicate ID, empty title or author, invalid or unknown ID, issuing a book that isn't available, returning a book that isn't issued, removing an issued book, invalid menu choice). Every operation returns `Result`, `find` returns `Option`, and the menu prints the error and keeps going. Nothing panics on bad input.

## Ownership and borrowing

- **Adding:** `add(book: Book)` takes ownership. The book moves into the map, and the caller can't use it afterwards.
- **Displaying and searching:** `iter`, `find` and `search_title` return `&Book` references into the map. No book is cloned.
- **Updating, issuing and returning:** these use `get_mut` and change the book in place through a `&mut` borrow.
- **Removing:** `remove` moves the `Book` out of the map and returns it to the caller, who now owns it. The map no longer holds it. No dangling reference can exist, because `remove` takes `&mut self`, so no other borrow of the library can be alive at the same time. When the caller's value goes out of scope, its `String`s are freed. Nothing is copied or cloned.

## Known limitations

- Data lives only in memory, so every run starts from the five sample records and nothing is saved.
- A new book always starts as `Available`. The menu has no option to put a book into `Maintenance`, because the specification doesn't ask for one. The status exists and is enforced, though: a `Maintenance` book can't be issued and can be removed.
- Title search is a case-insensitive substring match, not a fuzzy search.
- Closing input (Ctrl-D) exits the program.
