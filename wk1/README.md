# Library Inventory Management System

A menu-driven command-line application in Rust that lets a librarian add,
display, search, update, issue, return and remove books. Five sample books are
loaded at startup.

## Build and run

Requires a Rust toolchain with edition 2024 support (Rust 1.85 or newer).

```sh
cargo build
cargo run
cargo test
```

## Project structure

| File | Contents |
|------|----------|
| `src/book.rs` | `Book`, `BookStatus`, `BookUpdate` and per-book rules |
| `src/library.rs` | `Library`, the `HashMap<u32, Book>` inventory |
| `src/error.rs` | `LibraryError` and its messages |
| `src/cli.rs` | Menu, prompts and output |
| `src/main.rs` | Program entry point |
| `tests/library_tests.rs` | Tests |

## Status rules

| Status | Issue | Return | Remove |
|--------|-------|--------|--------|
| Available | yes | no | yes |
| Issued | no | yes | no |
| Maintenance | no | no | yes |

## Ownership and borrowing

- `Library` owns the `HashMap`, and the map owns every `Book`.
- `add_book(&mut self, book: Book)` takes the book by value, so it is *moved*
  into the map. The caller cannot use it afterwards.
- `find_by_id`, `all_books` and `search_by_title` return references (`&Book`),
  so reading never moves or clones a book.
- Issue, return and update use a mutable borrow (`&mut Book`) and change the
  book in place.

### What happens when a book is removed

`HashMap::remove` takes the entry out of the map and returns `Option<Book>`.
Ownership **moves** from the collection to the caller: `remove_book` returns
the `Book`, and the menu prints it. When that variable goes out of scope the
book is dropped and its `String` fields are freed. The map no longer holds it,
so a later lookup of that ID returns `None`.

The borrow checker does not allow a book to be removed while a reference to it
is still in use. This is why `remove_book` first copies out the status
(`BookStatus` is `Copy`), which ends the shared borrow, and only then mutably
borrows the map.

## Error handling

`Option` is used where absence is normal (`find_by_id`, unchanged fields in
`BookUpdate`). Operations that can fail return `Result<_, LibraryError>`. The
menu prints the error and carries on. Invalid menu selections are reported and
the menu is shown again.

## Known limitations

- Data is held in memory only and is lost on exit.
- There is no menu option to change an existing book's status to or from
  Maintenance; it can only be chosen when a book is added.
- A book's ID cannot be changed.
- No borrower names, issue dates or due dates are recorded.
- An update cannot clear a category, because a blank entry keeps the old value.
- Title search is a simple case-insensitive substring match.
- Long text can push table columns out of alignment.
