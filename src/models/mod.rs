//! Aggregation module for all data models.
//!
//! This module serves as a convenient entry point for importing all data model modules.
//! It re-exports the individual model modules to simplify imports from other parts of the application.
//!
//! # Examples
//!
//! Instead of importing each model separately:
//! ```rust
//! use library_management_system::models::book::Book;
//! use library_management_system::models::user::User;
//! use library_management_system::models::library::Library;
//! ```
//!
//! You can import the entire models module:
//! ```rust
//! use library_management_system::models::{book, user, library};
//! ```

pub mod book;
pub mod library;
pub mod user;
