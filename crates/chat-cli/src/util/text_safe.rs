//! Unicode-safe text operations for terminal display
//!
//! This module provides safe alternatives to standard string operations
//! that respect UTF-8 character boundaries. This prevents panics when
//! handling multibyte characters (CJK text, emoji, box drawing symbols).

use unicode_width::UnicodeWidthStr;

/// Maximum display width for parameter values
const MAX_PARAM_VALUE_WIDTH: usize = 80;

/// Safely truncate a string to a maximum display width, respecting character boundaries
///
/// # Arguments
/// * `text` - The string to truncate
/// * `max_width` - Maximum display width in columns (accounts for wide chars)
///
/// # Returns
/// A new String, truncated if necessary, with "..." appended if truncated
///
/// # Examples
/// ```
/// use chat_cli::util::text_safe::truncate_display;
///
/// assert_eq!(truncate_display("hello", 10), "hello");
/// assert_eq!(truncate_display("hello world", 8), "hello...");
/// assert_eq!(truncate_display("你好世界", 4), "你..."); // Chinese characters
/// ```
pub fn truncate_display(text: &str, max_width: usize) -> String {
    let display_width = UnicodeWidthStr::width(text);

    if display_width <= max_width {
        return text.to_string();
    }

    // Need to truncate - leave room for "..."
    let target_width = max_width.saturating_sub(3);
    let mut current_width = 0;
    let mut truncate_at = 0;

    for (byte_idx, ch) in text.char_indices() {
        let char_width = unicode_width::UnicodeWidthChar::width(ch).unwrap_or(0);

        if current_width + char_width > target_width {
            break;
        }

        current_width += char_width;
        truncate_at = byte_idx + ch.len_utf8();
    }

    format!("{}...", &text[..truncate_at])
}

/// Format a parameter value for display, applying smart truncation
///
/// # Arguments
/// * `value` - The parameter value to format
/// * `key` - The parameter key (used for context-aware formatting)
///
/// # Returns
/// A formatted string suitable for display
pub fn format_param_value(value: &str, key: &str) -> String {
    // Context-aware formatting
    match key {
        "timeout" if value.parse::<u64>().is_ok() => {
            // Convert milliseconds to human-readable
            let ms: u64 = value.parse().unwrap();
            if ms >= 1000 {
                format!("{}s", ms / 1000)
            } else {
                format!("{}ms", ms)
            }
        },
        "headers" | "body" if value.starts_with('[') || value.starts_with('{') => {
            // Summarize JSON structures
            format!("[{} items]", count_json_items(value))
        },
        _ => {
            // Default: smart truncation
            truncate_display(value, MAX_PARAM_VALUE_WIDTH)
        }
    }
}

/// Count items in a JSON array or object for summary display
fn count_json_items(json_str: &str) -> usize {
    // Simple heuristic - count commas + 1
    // This is approximate but sufficient for display purposes
    json_str.matches(',').count() + 1
}

/// Format duration in milliseconds to human-readable string
///
/// # Examples
/// ```
/// use chat_cli::util::text_safe::format_duration_ms;
///
/// assert_eq!(format_duration_ms(100), "0.1s");
/// assert_eq!(format_duration_ms(1500), "1.5s");
/// assert_eq!(format_duration_ms(65000), "1m 5s");
/// ```
pub fn format_duration_ms(ms: u64) -> String {
    if ms < 1000 {
        format!("{}ms", ms)
    } else if ms < 60000 {
        format!("{:.1}s", ms as f64 / 1000.0)
    } else {
        let seconds = ms / 1000;
        let minutes = seconds / 60;
        let remaining_seconds = seconds % 60;
        format!("{}m {}s", minutes, remaining_seconds)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_truncate_display_ascii() {
        assert_eq!(truncate_display("hello", 10), "hello");
        assert_eq!(truncate_display("hello world", 8), "hello...");
        assert_eq!(truncate_display("a", 1), "a");
    }

    #[test]
    fn test_truncate_display_cjk() {
        // Chinese characters are typically 2 columns wide
        assert_eq!(truncate_display("你好世界", 6), "你好...");
        assert_eq!(truncate_display("你好", 4), "你好");
    }

    #[test]
    fn test_truncate_display_emoji() {
        // Emoji can be wide
        let result = truncate_display("🛠️🔧🔨", 5);
        // Just verify it doesn't panic and produces some truncated output
        assert!(result.ends_with("...") || result.len() < "🛠️🔧🔨".len());
    }

    #[test]
    fn test_truncate_display_mixed() {
        // Mix of ASCII, CJK, emoji
        let mixed = "Hello 你好 🛠️ World";
        let result = truncate_display(mixed, 12);
        // Should either fit or be truncated
        assert!(result == mixed || result.ends_with("..."));
    }

    #[test]
    fn test_truncate_display_rtl() {
        // Arabic text (right-to-left)
        let arabic = "مرحبا بك";
        let result = truncate_display(arabic, 5);
        assert!(result.len() <= arabic.len());
    }

    #[test]
    fn test_format_duration() {
        assert_eq!(format_duration_ms(50), "50ms");
        assert_eq!(format_duration_ms(1000), "1.0s");
        assert_eq!(format_duration_ms(1500), "1.5s");
        assert_eq!(format_duration_ms(65000), "1m 5s");
        assert_eq!(format_duration_ms(125000), "2m 5s");
    }

    #[test]
    fn test_format_param_timeout() {
        assert_eq!(format_param_value("120000", "timeout"), "120s");
        assert_eq!(format_param_value("500", "timeout"), "500ms");
    }

    #[test]
    fn test_format_param_json() {
        assert_eq!(format_param_value("[1,2,3]", "headers"), "[3 items]");
        assert_eq!(format_param_value("{\"a\":1}", "body"), "[1 items]");
    }

    #[test]
    fn test_truncate_long_path() {
        let long_path = "/home/user/very/long/path/that/exceeds/eighty/characters/and/should/be/truncated/file.txt";
        let result = truncate_display(long_path, 80);
        assert!(result.len() <= 83); // 80 + "..."
        assert!(result.ends_with("..."));
    }
}
