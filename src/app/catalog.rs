use std::collections::{HashMap, VecDeque};

use crate::domain::{Finding, Inspiration, ItemId, SourceId};
use crate::error::{MuseError, Result};

/// Everything found during this server's lifetime, addressable by short id.
/// The same finding seen twice keeps its first id. Oldest entries fall out
/// once `capacity` is reached.
pub struct Catalog {
    capacity: usize,
    items: HashMap<ItemId, Inspiration>,
    by_key: HashMap<String, ItemId>,
    order: VecDeque<ItemId>,
    counters: HashMap<SourceId, u32>,
}

impl Catalog {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity: capacity.max(1),
            items: HashMap::new(),
            by_key: HashMap::new(),
            order: VecDeque::new(),
            counters: HashMap::new(),
        }
    }

    pub fn admit(&mut self, source: SourceId, finding: Finding) -> Inspiration {
        if let Some(known) = self.by_key.get(finding.key()).and_then(|id| self.items.get(id)) {
            return known.clone();
        }
        let n = self.counters.entry(source).or_insert(0);
        *n += 1;
        let id = ItemId::new(source, *n);
        self.by_key.insert(finding.key().to_owned(), id.clone());
        let item = Inspiration::new(id.clone(), source, finding);
        self.items.insert(id.clone(), item.clone());
        self.order.push_back(id);
        self.evict();
        item
    }

    /// Looks up every id or fails on the first unknown one.
    pub fn resolve<S: AsRef<str>>(&self, ids: &[S]) -> Result<Vec<Inspiration>> {
        ids.iter()
            .map(|raw| {
                let raw = raw.as_ref();
                ItemId::parse(raw)
                    .and_then(|id| self.items.get(&id).cloned())
                    .ok_or_else(|| MuseError::UnknownItem(raw.to_owned()))
            })
            .collect()
    }

    fn evict(&mut self) {
        while self.order.len() > self.capacity {
            if let Some(old) = self.order.pop_front()
                && let Some(item) = self.items.remove(&old)
            {
                self.by_key.remove(item.finding().key());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finding(link: &str) -> Finding {
        Finding::new(Some(link.into()), format!("{link}.jpg"), format!("{link}.jpg"), String::new())
    }

    #[test]
    fn dedupes_numbers_per_source_and_evicts_oldest() {
        let mut c = Catalog::new(2);
        let a = c.admit(SourceId::Behance, finding("a"));
        assert_eq!(c.admit(SourceId::Behance, finding("a")).id(), a.id());
        let b = c.admit(SourceId::Dribbble, finding("b"));
        assert_eq!((a.id().as_str(), b.id().as_str()), ("be-1", "dr-1"));
        c.admit(SourceId::Behance, finding("c"));
        assert!(c.resolve(&["be-1"]).is_err());
        assert_eq!(c.resolve(&["dr-1", "be-2"]).unwrap().len(), 2);
    }
}
