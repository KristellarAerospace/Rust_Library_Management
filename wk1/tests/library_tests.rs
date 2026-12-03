use wk1::book::{Book, BookStatus, BookUpdate};
use wk1::cli;
use wk1::error::LibraryError;
use wk1::library::Library;

fn book(id: u32, title: &str, status: BookStatus) -> Book {
    Book::new(id, title, "Author", "Category", status).expect("valid test book")
}

fn library_with(status: BookStatus) -> Library {
    let mut library = Library::new();
    library
        .add_book(book(1, "Rust Programming", status))
        .unwrap();
    library
}

#[test]
fn adds_a_book() {
    let library = library_with(BookStatus::Available);
    assert_eq!(library.all_books().len(), 1);
    assert_eq!(library.find_by_id(1).unwrap().title(), "Rust Programming");
}

#[test]
fn rejects_duplicate_id_and_keeps_original() {
    let mut library = library_with(BookStatus::Available);
    let result = library.add_book(book(1, "Other", BookStatus::Available));
    assert_eq!(result, Err(LibraryError::DuplicateId(1)));
    assert_eq!(library.find_by_id(1).unwrap().title(), "Rust Programming");
}

#[test]
fn rejects_empty_title() {
    let result = Book::new(1, "   ", "Author", "Category", BookStatus::Available);
    assert_eq!(result, Err(LibraryError::EmptyTitle));
}

#[test]
fn rejects_empty_author() {
    let result = Book::new(1, "Title", "", "Category", BookStatus::Available);
    assert_eq!(result, Err(LibraryError::EmptyAuthor));
}

#[test]
fn finds_an_existing_book_by_id_and_title() {
    let library = library_with(BookStatus::Available);
    assert!(library.find_by_id(1).is_some());
    assert_eq!(library.search_by_title("rust")[0].id(), 1);
}

#[test]
fn does_not_find_a_missing_book() {
    let library = library_with(BookStatus::Available);
    assert!(library.find_by_id(99).is_none());
    assert!(library.search_by_title("Haskell").is_empty());
    assert!(library.search_by_title("  ").is_empty());
}

#[test]
fn issues_an_available_book() {
    let mut library = library_with(BookStatus::Available);
    assert_eq!(library.issue_book(1), Ok(()));
    assert_eq!(library.find_by_id(1).unwrap().status(), BookStatus::Issued);
}

#[test]
fn prevents_issuing_an_issued_book() {
    let mut library = library_with(BookStatus::Issued);
    assert_eq!(library.issue_book(1), Err(LibraryError::AlreadyIssued(1)));
}

#[test]
fn prevents_issuing_a_book_under_maintenance() {
    let mut library = library_with(BookStatus::Maintenance);
    assert_eq!(
        library.issue_book(1),
        Err(LibraryError::UnderMaintenance(1))
    );
}

#[test]
fn returns_an_issued_book() {
    let mut library = library_with(BookStatus::Issued);
    assert_eq!(library.return_book(1), Ok(()));
    assert_eq!(
        library.find_by_id(1).unwrap().status(),
        BookStatus::Available
    );
}

#[test]
fn prevents_returning_a_book_that_is_not_issued() {
    for status in [BookStatus::Available, BookStatus::Maintenance] {
        let mut library = library_with(status);
        assert_eq!(library.return_book(1), Err(LibraryError::NotIssued(1)));
    }
}

#[test]
fn removes_available_and_maintenance_books() {
    for status in [BookStatus::Available, BookStatus::Maintenance] {
        let mut library = library_with(status);
        assert_eq!(library.remove_book(1).unwrap().id(), 1);
        assert!(library.find_by_id(1).is_none());
    }
}

#[test]
fn does_not_remove_issued_or_missing_books() {
    let mut library = library_with(BookStatus::Issued);
    assert_eq!(
        library.remove_book(1),
        Err(LibraryError::CannotRemoveIssued(1))
    );
    assert_eq!(library.remove_book(99), Err(LibraryError::NotFound(99)));
    assert!(library.find_by_id(1).is_some());
}

#[test]
fn invalid_update_changes_nothing() {
    let mut library = library_with(BookStatus::Available);
    let changes = BookUpdate {
        title: Some("New Title".to_string()),
        author: Some("  ".to_string()),
        category: None,
    };
    assert_eq!(
        library.update_book(1, changes),
        Err(LibraryError::EmptyAuthor)
    );
    assert_eq!(library.find_by_id(1).unwrap().title(), "Rust Programming");
}

#[test]
fn rejects_invalid_ids() {
    for input in ["", "abc", "-1", "1.5", "4294967296"] {
        assert!(matches!(
            cli::parse_id(input),
            Err(LibraryError::InvalidId(_))
        ));
    }
    assert_eq!(cli::parse_id(" 101 "), Ok(101));
}

#[test]
fn menu_survives_bad_input_and_end_of_input() {
    let mut library = Library::new();
    // Bad choice, bad ID, non-UTF-8 bytes, then input ends in the middle of "add".
    let mut input: &[u8] = b"9\n5\nabc\n\xff\n1\n7\n";
    let mut output = Vec::new();
    cli::run(&mut library, &mut input, &mut output).unwrap();
    let text = String::from_utf8(output).unwrap();
    assert!(text.contains("Invalid menu selection"));
    assert!(text.contains("Invalid Book ID 'abc'"));
    assert!(library.all_books().is_empty());
}
