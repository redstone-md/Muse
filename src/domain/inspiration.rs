use std::fmt;

use super::{Finding, SourceId};

/// Short handle such as `be-12`, stable for the life of the server.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ItemId(String);

impl ItemId {
    pub fn new(source: SourceId, n: u32) -> Self {
        Self(format!("{}-{n}", source.prefix()))
    }

    pub fn parse(raw: &str) -> Option<Self> {
        let raw = raw.trim();
        let (prefix, n) = raw.split_once('-')?;
        SourceId::from_prefix(prefix)?;
        n.parse::<u32>().ok()?;
        Some(Self(raw.to_owned()))
    }

    #[cfg(test)]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ItemId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A finding that has entered the catalog and can be referred to by id.
#[derive(Debug, Clone)]
pub struct Inspiration {
    id: ItemId,
    source: SourceId,
    finding: Finding,
}

impl Inspiration {
    pub fn new(id: ItemId, source: SourceId, finding: Finding) -> Self {
        Self { id, source, finding }
    }

    pub fn id(&self) -> &ItemId {
        &self.id
    }

    pub fn source(&self) -> SourceId {
        self.source
    }

    pub fn finding(&self) -> &Finding {
        &self.finding
    }

    /// One line for tool output: id, site, title, author, link.
    pub fn summary(&self) -> String {
        let f = &self.finding;
        let title = if f.title().is_empty() { "untitled" } else { f.title() };
        let by = f.author().map(|a| format!(" by {a}")).unwrap_or_default();
        let link = f.page_url().unwrap_or(f.image_url());
        format!("{} [{}] {title}{by} - {link}", self.id, self.source)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn item_ids_round_trip_and_reject_garbage() {
        let id = ItemId::new(SourceId::Behance, 7);
        assert_eq!(id.as_str(), "be-7");
        assert_eq!(ItemId::parse(" be-7 "), Some(id));
        assert_eq!(ItemId::parse("zz-1"), None);
        assert_eq!(ItemId::parse("be-x"), None);
    }
}
