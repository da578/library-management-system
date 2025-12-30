//! Core library management system module.
//!
//! This module contains the main `Library` struct which manages the entire library system,
//! including book inventory, user registry, and borrowing operations.
//! The implementation uses reference counting (`Rc`) and interior mutability (`RefCell`)
//! to enable shared ownership of book and user data across different parts of the system.

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use chrono::Local;
use compact_str::{CompactString, ToCompactString};
use regex::Regex;

use crate::{
    enums::LibraryError,
    models::{book::Book, user::User},
    utils::truncate_string,
};

/// Main library management system.
///
/// The `Library` struct manages three core components:
/// 1. Book inventory (`book_inventory`)
/// 2. User registry (`users_registry`)
/// 3. Borrowed books tracking (`borrowed_books`)
///
/// Each book and user is stored using `Rc<RefCell<T>>` to allow shared ownership
/// and internal mutability.
///
/// # Fields
///
/// * `book_inventory` - Maps book IDs to book instances
/// * `users_registry` - Maps user IDs to user instances
/// * `borrowed_books` - Tracks which books are borrowed by which users
pub struct Library {
    book_inventory: HashMap<CompactString, Rc<RefCell<Book>>>,
    pub users_registry: HashMap<CompactString, Rc<RefCell<User>>>,
    pub borrowed_books: HashMap<CompactString, Vec<CompactString>>,
}

impl Library {
    /// Creates a new empty library instance.
    ///
    /// # Returns
    ///
    /// A new `Library` instance with empty inventories and registries.
    ///
    /// # Examples
    ///
    /// ```
    /// use library_management_system::models::library::Library;
    ///
    /// let library = Library::new();
    /// ```
    pub fn new() -> Self {
        Self {
            book_inventory: HashMap::new(),
            users_registry: HashMap::new(),
            borrowed_books: HashMap::new(),
        }
    }

    /// Initializes sample data for demonstration purposes.
    ///
    /// This method populates the library with 5 sample books and 3 sample users,
    /// and sets up initial borrowing relationships. It's primarily used for
    /// demonstration and testing purposes.
    pub fn initialize_sample_data(&mut self) {
        let sample_books = vec![
            Rc::new(RefCell::new(Book {
                id: "BK001".to_compact_string(),
                title: "The Rust Programming Language".to_compact_string(),
                author: "Steve Klabnik and Carol Nichols".to_compact_string(),
                publication_year: 2018,
                is_available: true,
                borrower_id: None,
            })),
            Rc::new(RefCell::new(Book {
                id: "BK002".to_compact_string(),
                title: "Clean Code: A Handbook of Agile Software Craftsmanship".to_compact_string(),
                author: "Robert C. Martin".to_compact_string(),
                publication_year: 2008,
                is_available: false,
                borrower_id: Some("USR001".to_compact_string()),
            })),
            Rc::new(RefCell::new(Book {
                id: "BK003".to_compact_string(),
                title: "Design Patterns: Elements of Reusable Object-Oriented Software"
                    .to_compact_string(),
                author: "Erich Gamma, Richard Helm, Ralph Johnson, John Vlissides"
                    .to_compact_string(),
                publication_year: 1994,
                is_available: true,
                borrower_id: None,
            })),
            Rc::new(RefCell::new(Book {
                id: "BK004".to_compact_string(),
                title: "Rust in Action".to_compact_string(),
                author: "Tim McNamara".to_compact_string(),
                publication_year: 2021,
                is_available: true,
                borrower_id: None,
            })),
            Rc::new(RefCell::new(Book {
                id: "BK005".to_compact_string(),
                title: "The Pragmatic Programmer: Your Journey to Mastery".to_compact_string(),
                author: "Andrew Hunt and David Thomas".to_compact_string(),
                publication_year: 2019,
                is_available: false,
                borrower_id: Some("USR002".to_compact_string()),
            })),
        ];

        for book in sample_books.into_iter() {
            self.book_inventory
                .insert(book.borrow().id.clone(), Rc::clone(&book));
        }

        let sample_users = vec![
            Rc::new(RefCell::new(User {
                id: "USR001".to_compact_string(),
                name: "John Doe".to_compact_string(),
                email: "john.doe@example.com".to_compact_string(),
                membership_date: "2025-01-01".to_compact_string(),
            })),
            Rc::new(RefCell::new(User {
                id: "USR002".to_compact_string(),
                name: "Jane Smith".to_compact_string(),
                email: "jane.smith@example.com".to_compact_string(),
                membership_date: "2025-01-05".to_compact_string(),
            })),
            Rc::new(RefCell::new(User {
                id: "USR003".to_compact_string(),
                name: "Alice Johnson".to_compact_string(),
                email: "alice.johnson@example.com".to_compact_string(),
                membership_date: "2025-01-10".to_compact_string(),
            })),
        ];

        for user in sample_users.into_iter() {
            self.users_registry
                .insert(user.borrow().id.clone(), Rc::clone(&user));
        }

        self.borrowed_books.insert(
            "USR001".to_compact_string(),
            vec!["BK002".to_compact_string()],
        );
        self.borrowed_books.insert(
            "USR002".to_compact_string(),
            vec!["BK005".to_compact_string()],
        );
    }

    /// Adds a new book to the library inventory.
    ///
    /// # Arguments
    ///
    /// * `id` - Unique identifier for the book
    /// * `title` - Title of the book
    /// * `author` - Author of the book
    /// * `publication_year` - Year of publication
    /// * `is_available` - Initial availability status
    /// * `borrower_id` - ID of current borrower if not available
    pub fn add_book(
        &mut self,
        id: CompactString,
        title: CompactString,
        author: CompactString,
        publication_year: u32,
        is_available: bool,
        borrower_id: Option<CompactString>,
    ) {
        let book = Rc::new(RefCell::new(Book {
            id: id.clone(),
            title,
            author,
            publication_year,
            is_available,
            borrower_id,
        }));

        self.book_inventory.insert(id.clone(), Rc::clone(&book));
    }

    /// Registers a new user in the library system.
    ///
    /// # Arguments
    ///
    /// * `id` - Unique identifier for the user
    /// * `name` - Full name of the user
    /// * `email` - Email address of the user (validated format)
    ///
    /// # Returns
    ///
    /// * `Ok(())` if registration is successful
    /// * `Err(LibraryError::InvalidInput)` if email format is invalid
    ///
    /// # Errors
    ///
    /// Returns `LibraryError::InvalidInput` if the provided email address
    /// does not match the required format.
    pub fn register_user(
        &mut self,
        id: CompactString,
        name: CompactString,
        email: CompactString,
    ) -> Result<(), LibraryError> {
        if !self.validate_email(&email) {
            return Err(LibraryError::InvalidInput);
        }

        let current_date = Local::now().format("%Y-%m-%d").to_compact_string();
        let user = Rc::new(RefCell::new(User {
            id: id.clone(),
            name,
            email,
            membership_date: current_date,
        }));

        self.users_registry.insert(id.clone(), Rc::clone(&user));
        self.borrowed_books.entry(id.clone()).or_insert(Vec::new());

        Ok(())
    }

    /// Borrows a book for a specific user.
    ///
    /// # Arguments
    ///
    /// * `user_id` - ID of the user borrowing the book
    /// * `book_id` - ID of the book to be borrowed
    ///
    /// # Returns
    ///
    /// * `Ok(())` if borrowing is successful
    /// * `Err(LibraryError)` with specific error variant if borrowing fails
    ///
    /// # Errors
    ///
    /// This function will return an error if:
    /// * `LibraryError::UserNotFound` - User ID doesn't exist in the system
    /// * `LibraryError::BookNotFound` - Book ID doesn't exist in the inventory
    /// * `LibraryError::BookNotAvailable` - Book is not available for borrowing
    /// * `LibraryError::UserHasMaxBorrowedBooks` - User already has 3 borrowed books
    pub fn borrow_book(&mut self, user_id: &str, book_id: &str) -> Result<(), LibraryError> {
        if !self.users_registry.contains_key(user_id) {
            return Err(LibraryError::UserNotFound);
        }

        let book = self
            .book_inventory
            .get_mut(book_id)
            .ok_or(LibraryError::BookNotFound)?;

        if !book.borrow().is_available {
            return Err(LibraryError::BookNotAvailable);
        }

        let borrowed_count = self
            .borrowed_books
            .get(user_id)
            .map(|books| books.len())
            .unwrap_or(0);

        if borrowed_count >= 3 {
            return Err(LibraryError::UserHasMaxBorrowedBooks);
        }

        book.borrow_mut().is_available = false;
        book.borrow_mut().borrower_id = Some(user_id.to_compact_string());

        if let Some(user_books) = self.borrowed_books.get_mut(user_id) {
            user_books.push(book_id.to_compact_string());
        }

        return Ok(());
    }

    /// Returns a borrowed book to the library.
    ///
    /// # Arguments
    ///
    /// * `user_id` - ID of the user returning the book
    /// * `book_id` - ID of the book being returned
    ///
    /// # Returns
    ///
    /// * `Ok(())` if book is successfully returned
    /// * `Err(LibraryError)` with specific error variant if return fails
    ///
    /// # Errors
    ///
    /// This function will return an error if:
    /// * `LibraryError::UserNotFound` - User ID doesn't exist in the system
    /// * `LibraryError::BookNotFound` - Book ID doesn't exist in the inventory
    /// * `LibraryError::InvalidInput` - Book is not borrowed by the specified user
    pub fn return_book(&mut self, user_id: &str, book_id: &str) -> Result<(), LibraryError> {
        if !self.users_registry.contains_key(user_id) {
            return Err(LibraryError::UserNotFound);
        }

        let book = self
            .book_inventory
            .get_mut(book_id)
            .ok_or(LibraryError::BookNotFound)?;

        let user_books = self
            .borrowed_books
            .get_mut(user_id)
            .ok_or(LibraryError::UserNotFound)?;
        if !user_books.contains(&book_id.to_compact_string()) {
            return Err(LibraryError::InvalidInput);
        }

        book.borrow_mut().is_available = true;
        book.borrow_mut().borrower_id = None;
        user_books.retain(|id| id != book_id);

        Ok(())
    }

    /// Searches for books by title (case-insensitive).
    ///
    /// # Arguments
    ///
    /// * `query` - Search term to find in book titles
    ///
    /// # Returns
    ///
    /// A vector of references to books whose titles contain the search query.
    /// The search is case-insensitive.
    ///
    /// # Examples
    ///
    /// ```
    /// let results = library.search_book_by_title("rust");
    /// ```
    pub fn search_book_by_title(&self, query: &str) -> Vec<&Rc<RefCell<Book>>> {
        let query_lower = query.to_lowercase();
        self.book_inventory
            .values()
            .filter(|book| book.borrow().title.to_lowercase().contains(&query_lower))
            .collect()
    }

    /// Retrieves all books borrowed by a specific user.
    ///
    /// # Arguments
    ///
    /// * `user_id` - ID of the user whose borrowed books to retrieve
    ///
    /// # Returns
    ///
    /// * `Some(Vec<&Rc<RefCell<Book>>>)` if user has borrowed books
    /// * `None` if user has no borrowed books or doesn't exist
    pub fn get_user_borrowed_books(&self, user_id: &str) -> Option<Vec<&Rc<RefCell<Book>>>> {
        self.borrowed_books.get(user_id).and_then(|book_ids| {
            let borrowed_book = book_ids
                .iter()
                .filter_map(|book_id| self.book_inventory.get(book_id))
                .collect::<Vec<&Rc<RefCell<Book>>>>();
            if borrowed_book.is_empty() {
                None
            } else {
                Some(borrowed_book)
            }
        })
    }

    /// Displays all available books in a formatted table.
    ///
    /// This method prints a formatted table of all books currently available for borrowing.
    /// The table includes book ID, title, author, and publication year.
    pub fn display_available_books(&self) {
        println!("\n===== Available Books =====");

        if self.book_inventory.is_empty() {
            println!("No available books.");
            return;
        }

        println!("{}", "-".repeat(95));
        println!(
            "| {:<8} | {:<40} | {:<30} | {} |",
            "ID", "Title", "Author", "Year"
        );
        println!("{}", "-".repeat(95));
        for (book_id, _) in &self.book_inventory {
            if let Some(book) = self
                .book_inventory
                .get(book_id)
                .filter(|book| book.borrow().is_available)
            {
                println!(
                    "| {:<8} | {:<40} | {:<30} | {} |",
                    book.borrow().id,
                    truncate_string(&book.borrow().title, 40),
                    truncate_string(&book.borrow().author, 30),
                    book.borrow().publication_year
                );
            }
        }

        println!("{}", "-".repeat(95));
        println!(
            "\nTotal available books: {}",
            self.book_inventory
                .values()
                .filter(|book| book.borrow().is_available)
                .count()
        );
    }

    /// Returns the number of registered users.
    ///
    /// # Returns
    ///
    /// The total count of users in the registry.
    pub fn get_users_registry_len(&self) -> usize {
        self.users_registry.len()
    }

    /// Retrieves a book from the inventory by ID.
    ///
    /// # Arguments
    ///
    /// * `book_id` - ID of the book to retrieve
    ///
    /// # Returns
    ///
    /// * `Some(&Rc<RefCell<Book>>)` if book exists in inventory
    /// * `None` if book doesn't exist
    pub fn get_book_inventory(&self, book_id: &str) -> Option<&Rc<RefCell<Book>>> {
        self.book_inventory.get(book_id)
    }

    /// Counts the number of available books.
    ///
    /// # Returns
    ///
    /// The number of books currently available for borrowing.
    pub fn get_available_books(&self) -> usize {
        self.book_inventory
            .values()
            .filter(|book| book.borrow().is_available)
            .count()
    }

    /// Validates email format using regular expressions.
    ///
    /// # Arguments
    ///
    /// * `email` - Email address string to validate
    ///
    /// # Returns
    ///
    /// `true` if email format is valid, `false` otherwise.
    ///
    /// # Examples
    ///
    /// ```
    /// assert!(library.validate_email("user@example.com"));
    /// assert!(!library.validate_email("invalid-email"));
    /// ```
    fn validate_email(&self, email: &str) -> bool {
        Regex::new(r"^[-.\w]+@([-\w]+\.)+[-\w]{2,4}$")
            .unwrap()
            .is_match(email)
    }
}
