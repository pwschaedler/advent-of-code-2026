//! Shared utilities for use with each day's solution.

/// Read contents of clipboard and return as a String. Invalid strings will result in an empty
/// string.
pub fn read_clipboard() -> String {
    let clipboard = arboard::Clipboard::new();
    let Ok(mut clipboard) = clipboard else {
        return String::new();
    };

    clipboard.get_text().unwrap_or_default()
}
