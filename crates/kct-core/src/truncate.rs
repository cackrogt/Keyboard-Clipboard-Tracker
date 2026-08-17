//! Truncate text to a max character count (Unicode-aware).

/// Default max clipboard characters to store.
pub const CLIPBOARD_MAX_CHARS: usize = 1000;

/// Returns `(stored_text, was_truncated, original_char_count)`.
pub fn truncate_text(text: &str, max_chars: usize) -> (String, bool, usize) {
    let original_length = text.chars().count();
    if original_length <= max_chars {
        return (text.to_owned(), false, original_length);
    }
    let truncated: String = text.chars().take(max_chars).collect();
    (truncated, true, original_length)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaves_short_text_unchanged() {
        let (text, truncated, len) = truncate_text("hello", 1000);
        assert_eq!(text, "hello");
        assert!(!truncated);
        assert_eq!(len, 5);
    }

    #[test]
    fn truncates_long_text() {
        let input = "a".repeat(1500);
        let (text, truncated, len) = truncate_text(&input, 1000);
        assert_eq!(text.chars().count(), 1000);
        assert!(truncated);
        assert_eq!(len, 1500);
    }
}
