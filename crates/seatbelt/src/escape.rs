//! Single SBPL string-literal escaping boundary.

use sbpl::ops::{QuoteError, try_quote};

use crate::SeatbeltError;

/// Produces one quoted SBPL string literal from a validated policy value.
///
/// Quotes and backslashes have unambiguous escapes. Control characters are rejected instead of
/// encoded because Apple's private parser behavior is not a stable serialization contract for
/// them, and accepting literal newlines would make generated-policy review unsafe.
pub(crate) fn quoted(value: &str) -> Result<String, SeatbeltError> {
    // `try_quote` rejects ASCII control characters only; Sandy also rejects C1 (U+0080..=U+009F).
    if let Some((offset, character)) = value
        .char_indices()
        .find(|(_, character)| character.is_control())
    {
        return Err(QuoteError { offset, character }.into());
    }
    Ok(try_quote(value)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_quotes_and_backslashes() -> Result<(), SeatbeltError> {
        assert_eq!(quoted(r#"/tmp/a\"b"#)?, r#""/tmp/a\\\"b""#);
        Ok(())
    }

    #[test]
    fn rejects_control_characters() {
        for value in ["/tmp/a\nb", "/tmp/a\0b", "/tmp/a\u{7f}b", "/tmp/a\u{85}b"] {
            assert!(matches!(
                quoted(value),
                Err(SeatbeltError::ControlCharacter(QuoteError {
                    offset: 6,
                    ..
                }))
            ));
        }
    }
}
