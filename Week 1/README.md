# Library Inventory Management System (Rust)

Week 1 Assignment B. A menu-driven command-line application that lets a
librarian add, display, search, update, issue, return and remove books.
Built using only Week 1 topics (Days 1-6).

## Project structure
```
library_inventory/
├── Cargo.toml
├── README.md
└── src/
    └── main.rs   # data model, inventory logic, menu and unit tests (in labelled sections)
```
Everything is in one file with clear section comments (Q1 ... Q8), because
splitting into modules was not part of Week 1.

## Build and run
```
cargo build
cargo run
cargo test
```
Requires Rust (https://rustup.rs). No external crates. The program starts with
the 5 sample books from the question paper.

## Week 1 concepts used
| Day | Topic | Where it is used |
|-----|-------|------------------|
| 1 | Cargo, `println!`, variables, `mut`, shadowing | project setup, menu printing, `let keyword = keyword.trim()...` |
| 2 | Types, functions, loops, control flow | `loop` menu, `while` in `find_index`, `for` in search/display, input validation |
| 3 | Structs, `impl`, enums, `match` | `Book`, `Inventory`, `BookStatus`, `LibraryError`, status transitions |
| 4 | Ownership, borrowing, slices | `add_book(book)` moves; display/search borrow `&self`; `all_books()` returns `&[Book]` |
| 5 | `String`, `Vec`, `Option`, `Result`, `?` | `Vec<Book>`, `find_by_id -> Option<&Book>`, `Result<(), LibraryError>`, `check_title(..)?` |
| 6 | Unit tests, debugging | `#[cfg(test)]` module with 15 tests |

## Ownership when a book is removed (Q6.4)
`add_book(book)` takes the `Book` **by value**, so ownership moves into the
`Vec` and the old variable can no longer be used. `remove_book` calls
`Vec::remove`, which moves the `Book` **out** of the Vec and returns it as
`Ok(book)`; the Vec no longer owns it and later books shift left. The caller
now owns it. In `remove_menu` it is only printed, and when the `match` arm ends
Rust **drops** it and frees its `String`s automatically.

## Error handling
Duplicate ID, empty title, empty author, invalid or missing ID, issuing an
issued book, returning a book that isn't issued, removing an issued book and
invalid menu choices are all `LibraryError` values or `Option`/`Result`
results that are printed as messages. The program never panics on bad input.

## Unit tests
15 tests (the 8 required plus extras). Run `cargo test`.

## Known limitations
- Data is in memory only and resets when the program exits.
- A book can only be set to `Maintenance` when it is added (answer `y` to the maintenance question). There is no menu option to change it later.
- Title search is a case-insensitive "contains" match.
- IDs must be positive whole numbers (`u32`).
- Very long titles can misalign the table.
- No borrower records or due dates.
