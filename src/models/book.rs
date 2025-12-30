//! Module containing the `Book` struct definition.
//!
//! This module defines the data structure for representing books in the library management system.
//! Each book has a unique identifier, title, author information, publication year, availability status,
//! and optional borrower identification.

use compact_str::CompactString;

/// Represents a book in the library system.
///
/// A `Book` struct contains all necessary information about a physical book in the library,
/// including its identification details, metadata, and current borrowing status.
///
/// # Fields
///
/// * `id` - Unique identifier for the book (e.g., "BK001")
/// * `title` - Full title of the book
/// * `author` - Author or authors of the book
/// * `publication_year` - Year when the book was published
/// * `is_available` - Boolean indicating if the book can be borrowed
/// * `borrower_id` - Optional identifier of the user who currently has the book borrowed
///
/// # Examples
///
/// ```
/// use compact_str::CompactString;
/// use library_management_system::models::book::Book;
///
/// let book = Book {
///     id: "BK001".into(),
///     title: "The Rust Programming Language".into(),
///     author: "Steve Klabnik and Carol Nichols".into(),
///     publication_year: 2018,
///     is_available: true,
///     borrower_id: None,
/// };
/// ```
#[derive(Debug, Clone)]
pub struct Book {
    pub id: CompactString,
    pub title: CompactString,
    pub author: CompactString,
    pub publication_year: u32,
    pub is_available: bool,
    pub borrower_id: Option<CompactString>,
}
