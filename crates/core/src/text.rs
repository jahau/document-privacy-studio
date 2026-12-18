//! Making untrusted values safe to show.

/// Prepares a value read from a document for display in any output: trims and
/// collapses whitespace, makes control, bidirectional-formatting and invisible
/// characters visible as `[U+XXXX]` (so a crafted value cannot reorder or hide
/// text in a report), and shortens it to `max_chars` characters.
pub fn clean_value(raw: &str, max_chars: usize) -> String {
    let mut out = String::new();
    let mut chars = 0usize;
    let mut pending_space = false;
    for c in raw.chars() {
        if c.is_whitespace() && !is_format_char(c) {
            pending_space = !out.is_empty();
            continue;
        }
        let piece = if c.is_control() || is_format_char(c) {
            format!("[U+{:04X}]", c as u32)
        } else {
            c.to_string()
        };
        let add = usize::from(pending_space) + piece.chars().count();
        if chars + add > max_chars {
            out.push('…');
            return out;
        }
        if pending_space {
            out.push(' ');
            pending_space = false;
        }
        out.push_str(&piece);
        chars += add;
    }
    out
}

/// Characters that change how surrounding text is displayed without being visible.
fn is_format_char(c: char) -> bool {
    matches!(
        c,
        '\u{00AD}'
            | '\u{061C}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{FEFF}'
            | '\u{FFF9}'..='\u{FFFB}'
    )
}

/// True when a link target looks like a local or network file path, which can
/// reveal user names, folder structures or server names.
pub fn looks_like_file_path(target: &str) -> bool {
    let t = target.trim();
    let lower = t.to_ascii_lowercase();
    let b = t.as_bytes();
    lower.starts_with("file:")
        || t.starts_with("\\\\")
        || t.starts_with("//")
        || (b.len() >= 3
            && b[0].is_ascii_alphabetic()
            && b[1] == b':'
            && (b[2] == b'\\' || b[2] == b'/'))
        || lower.starts_with("/users/")
        || lower.starts_with("/home/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whitespace_is_collapsed_and_trimmed() {
        assert_eq!(clean_value("  Ada \n\t Lovelace  ", 100), "Ada Lovelace");
    }

    #[test]
    fn control_and_bidi_characters_are_made_visible() {
        assert_eq!(clean_value("a\u{202E}b", 100), "a[U+202E]b");
        assert_eq!(clean_value("a\u{7}b", 100), "a[U+0007]b");
        assert_eq!(clean_value("a\u{200B}b", 100), "a[U+200B]b");
    }

    #[test]
    fn long_values_are_shortened() {
        assert_eq!(clean_value("abcdef", 3), "abc…");
        assert_eq!(clean_value("abc", 3), "abc");
    }

    #[test]
    fn file_paths_are_recognised() {
        assert!(looks_like_file_path("file:///C:/Users/ada/template.dotx"));
        assert!(looks_like_file_path("C:\\Users\\ada\\x.xlsx"));
        assert!(looks_like_file_path("\\\\fileserver\\share\\x.docx"));
        assert!(looks_like_file_path("/Users/ada/x.docx"));
        assert!(!looks_like_file_path("https://example.com/"));
        assert!(!looks_like_file_path("mailto:ada@example.com"));
    }
}
