//! Module containing the `User` struct definition.
//!
//! This module defines the data structure for representing library users/members.
//! Each user has a unique identifier, personal information, contact details,
//! and membership registration date.
use compact_str::CompactString;

/// Represents a user/member of the library system.
///
/// A `User` struct contains all necessary information about a library member,
/// including identification details and contact information.
///
/// # Fields
///
/// * `id` - Unique identifier for the user (e.g., "USR001")
/// * `name` - Full name of the user
/// * `email` - Email address of the user
/// * `membership_date` - Date when the user registered as a library member (ISO format: YYYY-MM-DD)
///
/// # Examples
///
/// ```
/// use compact_str::CompactString;
/// use library_management_system::models::user::User;
///
/// let user = User {
///     id: "USR001".into(),
///     name: "John Doe".into(),
///     email: "john.doe@example.com".into(),
///     membership_date: "2025-01-01".into(),
/// };
/// ```
#[derive(Debug, Clone)]
pub struct User {
    pub id: CompactString,
    pub name: CompactString,
    pub email: CompactString,
    pub membership_date: CompactString,
}
