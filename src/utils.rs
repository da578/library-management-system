//! Utility functions for the library management system.
//!
//! This module provides helper functions that are used throughout the application,
//! including user input handling, string manipulation, and display formatting.

use compact_str::{CompactString, ToCompactString};
use std::io::{self, Write};

/// Truncates a string to a specified maximum length.
///
/// If the string exceeds the maximum length, it is truncated and an ellipsis ("...")
/// is appended to indicate that the string was shortened.
///
/// # Arguments
///
/// * `s` - The string to potentially truncate
/// * `max_length` - The maximum allowed length for the string
///
/// # Returns
///
/// A truncated version of the input string if it exceeds `max_length`,
/// otherwise the original string.
///
/// # Examples
///
/// ```
/// let result = truncate_string("The Rust Programming Language", 20);
/// assert_eq!(result, "The Rust Programmi...");
/// /// Truncates a string to a specified maximum length.
///```
///
/// If the string exceeds the maximum length, it is truncated and an ellipsis ("...")
/// is appended to indicate that the string was shortened.
///
/// # Arguments
///
/// * `s` - The string to potentially truncate
/// * `max_length` - The maximum allowed length for the string
///
/// # Returns
///
/// A truncated version of the input string if it exceeds `max_length`,
/// otherwise the original string.
///
/// # Examples
///
/// ```
/// let result = truncate_string("The Rust Programming Language", 20);
/// assert_eq!(result, "The Rust Programmi...");
/// ```
pub fn truncate_string(s: &str, max_length: usize) -> CompactString {
    if s.len() > max_length {
        format!("{}...", &s[0..max_length - 3]).to_compact_string()
    } else {
        s.to_compact_string()
    }
}

/// Prompts the user for input and returns the trimmed result.
///
/// # Arguments
///
/// * `prompt` - The message to display to the user before input
///
/// # Returns
///
/// The user's input as a `CompactString` with leading/trailing whitespace removed.
///
/// # Examples
///
/// ```
/// let name = get_input("Enter your name: ");
/// ```
pub fn get_input(prompt: &str) -> CompactString {
    print!("{}", prompt);
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let result = input.trim().to_compact_string();
    result
}
