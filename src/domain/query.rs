use crate::error::{MuseError, Result};

const MAX_CHARS: usize = 200;

/// A search phrase: trimmed, whitespace collapsed, non-empty and bounded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query(String);

impl Query {
    pub fn parse(raw: &str) -> Result<Self> {
        let text = raw.split_whitespace().collect::<Vec<_>>().join(" ");
        if text.is_empty() {
            return Err(MuseError::Invalid("query is empty".into()));
        }
        if text.chars().count() > MAX_CHARS {
            return Err(MuseError::Invalid(format!("query is longer than {MAX_CHARS} characters")));
        }
        Ok(Self(text))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Percent-encoded form for URL paths and query strings.
    pub fn encoded(&self) -> String {
        urlencoding::encode(&self.0).into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_and_rejects_blank() {
        assert_eq!(Query::parse("  dark   castle \n").unwrap().as_str(), "dark castle");
        assert_eq!(Query::parse("a b").unwrap().encoded(), "a%20b");
        assert!(Query::parse("   ").is_err());
        assert!(Query::parse(&"x".repeat(201)).is_err());
    }
}
