//! Main entry point for the Library Management System application.
//!
//! This module contains the primary application logic that initializes the library system
//! and provides a command-line interface (CLI) for user interaction. The application
//! allows users to perform various library operations through an interactive menu system.

use std::io;

use compact_str::{CompactString, ToCompactString};

use crate::{
    models::library::Library,
    utils::{get_input, truncate_string},
};

mod enums;
mod models;
mod utils;

/// Application entry point.
///
/// This function:
/// 1. Initializes the library system with sample data
/// 2. Displays an interactive menu to the user
/// 3. Processes user choices and performs corresponding operations
/// 4. Handles errors and provides feedback to the user
///
/// The application continues running until the user chooses to exit (option 8).
fn main() {
    println!("Initializing Library Management System...");
    let mut library = Library::new();
    library.initialize_sample_data();

    println!("Library initialized with sample data!");
    println!("Press Enter to continue...");
    io::stdin().read_line(&mut String::new()).unwrap();

    loop {
        clear_screen();
        display_menu();

        let choice = get_input("\nEnter your choice (1-8): ");
        match choice.as_str() {
            "1" => {
                library.display_available_books();
                wait_for_user();
            }
            "2" => {
                let query = get_input("\nEnter title to search: ");
                let results = library.search_book_by_title(&query);

                println!("\n===== Search Results for '{}' =====", query);
                if results.is_empty() {
                    println!("No books found matching your search.");
                } else {
                    println!("{}", "-".repeat(110));
                    println!(
                        "| {:<8} | {:<40} | {:<30} | {:<6} | {:<10} |",
                        "ID", "Title", "Author", "Year", "Status"
                    );
                    println!("{}", "-".repeat(110));

                    for book in results {
                        let status = if book.borrow().is_available {
                            "Available"
                        } else {
                            "Borrowed"
                        };
                        println!(
                            "| {:<8} | {:<40} | {:<30} | {:<6} | {:<10} |",
                            book.borrow().id,
                            truncate_string(&book.borrow().title, 40),
                            truncate_string(&book.borrow().author, 30),
                            book.borrow().publication_year,
                            status
                        );
                    }
                    println!("{}", "-".repeat(110));
                }
                wait_for_user();
            }
            "3" => {
                let user_id = get_input("\nEnter user ID: ");
                let book_id = get_input("Enter book ID to borrow: ");

                match library.borrow_book(&user_id, &book_id) {
                    Ok(_) => {
                        if let Some(book) = library.get_book_inventory(&book_id) {
                            if let Some(user) = library.users_registry.get(&user_id) {
                                println!(
                                    "Success! Book \"{}\" has been borrowed by {}.",
                                    book.borrow().title,
                                    user.borrow().name
                                );
                            }
                        }
                        println!(
                            "\nUpdated available books count: {}",
                            library.get_available_books()
                        )
                    }
                    Err(e) => {
                        eprintln!("\nError: {}", e);
                    }
                }
                wait_for_user();
            }
            "4" => {
                let user_id = get_input("\nEnter user ID: ");
                let book_id = get_input("Enter book ID to return: ");

                match library.return_book(&user_id, &book_id) {
                    Ok(_) => {
                        if let Some(book) = library.get_book_inventory(&book_id) {
                            println!(
                                "\nSuccess! Book \"{}\" has been returned successfully.",
                                book.borrow().title
                            );
                        }

                        println!(
                            "\nUpdated available books count: {}",
                            library.get_available_books()
                        );
                    }
                    Err(e) => {
                        eprintln!("\nError: {}", e);
                    }
                }
                wait_for_user();
            }
            "5" => {
                let user_id = get_input("\nEnter user ID: ");

                if let Some(user) = library.users_registry.get(&user_id) {
                    println!("\nUser: {} ({})", user.borrow().name, user.borrow().id);
                    println!("Email: {}", user.borrow().email);
                    println!("Membership since: {}", user.borrow().membership_date);

                    if let Some(borrowed_books) = library.get_user_borrowed_books(&user_id) {
                        println!("\nCurrently borrowed books: ({}/3)", borrowed_books.len());
                        for (i, book) in borrowed_books.iter().enumerate() {
                            println!(
                                "{}. \"{}\" by {} ({})",
                                i + 1,
                                book.borrow().title,
                                book.borrow().author,
                                book.borrow().id
                            );
                        }
                        println!("\nDue dates: {}", calculate_due_date(borrowed_books.len()))
                    } else {
                        println!("\nNo books currently borrowed.");
                    }
                } else {
                    eprintln!(
                        "\nError: User not found. Please register first or check the user ID."
                    )
                }
                wait_for_user();
            }
            "6" => {
                println!("\n===== Add New Book =====");
                let id = get_input("Book ID (e.g., BK006): ");
                let title = get_input("Title: ");
                let author = get_input("Author: ");
                let year_str = get_input("Publication Year: ");
                let publication_year = year_str.parse::<u32>().unwrap_or(2023);

                library.add_book(id, title, author, publication_year, true, None);

                println!("\nBook added successfully!");
                println!(
                    "Total books in library: {}",
                    library.get_users_registry_len()
                );
                wait_for_user();
            }
            "7" => {
                println!("\n===== Register New User =====");
                let user_id = get_input("User ID (e.g., USR004): ");
                let name = get_input("Name: ");
                let email = get_input("Email: ");

                match library.register_user(user_id, name, email) {
                    Ok(_) => {
                        println!("\nUser registered successfully!");
                        println!("Total users: {}", library.get_users_registry_len());
                    }
                    Err(e) => {
                        eprintln!("Error: {}", e);
                    }
                }
                wait_for_user();
            }
            "8" => {
                println!("\nExiting Library Management System...");
                println!("Thank you for using the system!");
                break;
            }
            _ => {
                println!("\nInvalid choice. Please enter a number between 1-8.");
                wait_for_user();
            }
        }
    }
}

/// Displays the main menu options to the user.
///
/// This function prints all available menu options with their corresponding numbers
/// and a separator line for visual clarity.
fn display_menu() {
    println!("===== Library Management System =====");
    println!("1. View all available books");
    println!("2. Search books by title");
    println!("3. Borrow a book");
    println!("4. Return a book");
    println!("5. View user's borrowed books");
    println!("6. Add new book");
    println!("7. Register new user");
    println!("8. Exit");
    println!("====================================");
}

/// Clears the console screen.
///
/// Uses ANSI escape codes to clear the terminal screen and move the cursor to the home position.
/// Note: This may not work on all terminal types or operating systems.
fn clear_screen() {
    print!("\x1B[2J\x1B[1;1H");
}

/// Waits for user to press Enter before continuing.
///
/// This function pauses program execution and waits for the user to press Enter,
/// providing a simple way to allow users to read output before the screen changes.
fn wait_for_user() {
    println!("\nPress Enter to continue...");
    io::stdin().read_line(&mut String::new()).unwrap();
}

/// Calculates due dates for borrowed books.
///
/// # Arguments
///
/// * `count` - Number of borrowed books to calculate due dates for
///
/// # Returns
///
/// A formatted string containing comma-separated due dates.
/// The first book is due in 14 days, and each subsequent book
/// has a due date 3 days after the previous one.
///
/// # Examples
///
/// ```
/// let due_dates = calculate_due_date(2);
/// // Returns something like "2025-01-14, 2025-01-17"
/// ```
fn calculate_due_date(count: usize) -> CompactString {
    if count == 0 {
        return CompactString::new("");
    }

    let now = chrono::Local::now();
    let dates = (1..=count)
        .map(|i| {
            let due_date = now + chrono::Duration::days(14 + (i as i64) * 3);
            format!("{}", due_date.format("%Y-%m-%d")).to_compact_string()
        })
        .collect::<Vec<CompactString>>();

    dates.join(", ").to_compact_string()
}
