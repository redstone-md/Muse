use futures::future::BoxFuture;

use super::{Finding, Query, SourceId};
use crate::error::Result;

/// Port for one site: turns a query into findings. Adapters live in `scrape`.
pub trait Scout: Send + Sync {
    fn source(&self) -> SourceId;

    fn search<'a>(&'a self, query: &'a Query, limit: usize) -> BoxFuture<'a, Result<Vec<Finding>>>;
}
