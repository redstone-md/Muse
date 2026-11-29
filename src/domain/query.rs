use crate::error::{MuseError, Result};

const MAX_CHARS: usize = 200;

/// Words that describe what the user wants the results *for* rather than what is in them.
/// Sites that rank by loose keyword overlap (Behance, Dribbble, Are.na) drift to unrelated
/// projects when these dominate a short query.
const FILLER_PHRASES: [&str; 1] = ["concept art"];
const FILLER_WORDS: [&str; 10] =
    ["inspiration", "inspo", "reference", "references", "ref", "refs", "moodboard", "ideas", "examples", "aesthetic"];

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

    /// The query without filler terms, or the query itself when nothing else would remain.
    pub fn essential(&self) -> Self {
        let mut text = format!(" {} ", self.0.to_lowercase());
        for phrase in FILLER_PHRASES {
            text = text.replace(&format!(" {phrase} "), " ");
        }
        let kept: Vec<&str> = text.split_whitespace().filter(|w| !FILLER_WORDS.contains(w)).collect();
        if kept.is_empty() { self.clone() } else { Self(kept.join(" ")) }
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
        assert_eq!(Query::parse("Ice cave concept art references").unwrap().essential().as_str(), "ice cave");
        assert_eq!(Query::parse("concept art").unwrap().essential().as_str(), "concept art");
        assert_eq!(Query::parse("art deco poster").unwrap().essential().as_str(), "art deco poster");
    }
}
