A library wants to develop a Library inventory Mangaement System to maintain its book record. Develop a command-line aplication in rust that allows a librarian to add, display search and issue book records.

The application must store book records using a Vec<Book> and implement appropriate functionality to prevent 

Task 1:
---------------------------------------------------------
Library management system
id: u32
title: String
author: String
category: String
status: BookStatus

Create a BookStatus enum with available and Issued
Implement a method to display book Information
------------------------------------------------------------

Task 2: Collecting and Adding Books

Store books inside a Vec<Book>
Add atleast 5 books to the collection
Prevent duplicate book IDs
Prevent empty book files

Task 3 - Ownership and borrowing
Create a function to display all books using references.
Create a function to search a book by ID without transferring ownership of the collection.
Create a function to issue a book by modifying its status through a mutable reference 

Task 4 - Error Handling
Book id not found 
Duplicate book iD
Attempt to issue an already-issued book
invalid user input 

Expected Application Menu:

1. Add new Book
2. Display All Books
3. Search Book
4. Update Book Details
5. Issue Book
6. Return Book
7. Remove Book
8. Exit


Book ID    |    Title     |    Author     |     Category     |    Status


