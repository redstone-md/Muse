const MAX_CHARS: usize = 48;

/// File-system-safe lowercase name: alphanumeric words joined by dashes.
pub fn slug(text: &str) -> String {
    let joined = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join("-");
    let cut: String = joined.chars().take(MAX_CHARS).collect();
    let cut = cut.trim_end_matches('-');
    if cut.is_empty() { "untitled".into() } else { cut.to_owned() }
}

/// Seconds since the Unix epoch, used to keep saved files from overwriting each other.
pub fn stamp() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs_are_safe() {
        assert_eq!(slug("Dark Fantasy: Castle!"), "dark-fantasy-castle");
        assert_eq!(slug("Тёмный замок"), "тёмный-замок");
        assert_eq!(slug(" / "), "untitled");
    }
}
