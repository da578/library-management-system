//! Custom error enumeration for the library management system.
//!
//! This module defines the `LibraryError` enum which represents all possible error conditions
//! that can occur during library operations. The enum implements the `Display` trait to
//! provide user-friendly error messages.

use std::fmt::Display;

/// Represents errors that can occur in the library management system.
///
/// This enum covers all possible error conditions that might arise during
/// library operations such as borrowing books, registering users, etc.
#[derive(Debug)]
pub enum LibraryError {
    /// The requested book does not exist in the library inventory.
    BookNotFound,

    /// The requested user does not exist in the user registry.
    UserNotFound,

    /// The requested book is not available for borrowing (already borrowed).
    BookNotAvailable,

    /// The input provided by the user is invalid or malformed.
    InvalidInput,

    /// The user has reached the maximum limit of borrowed books (3 books).
    UserHasMaxBorrowedBooks,
}

impl Display for LibraryError {
    /// Formats the error for display.
    ///
    /// Provides user-friendly error messages for each variant of `LibraryError`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LibraryError::BookNotFound => write!(f, "Book not found in the system"),
            LibraryError::UserNotFound => write!(f, "User not found in the system"),
            LibraryError::BookNotAvailable => write!(f, "Book not available for borrowing"),
            LibraryError::InvalidInput => write!(f, "Invalid input provided"),
            LibraryError::UserHasMaxBorrowedBooks => {
                write!(f, "User has reached maximum borrowed books limit (3 books)")
            }
        }
    }
}
