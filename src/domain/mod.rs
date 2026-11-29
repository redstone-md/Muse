//! Pure model: sites, queries, findings and catalogued inspirations. No I/O.

mod finding;
mod inspiration;
mod query;
mod scout;
mod source;

pub use finding::Finding;
pub use inspiration::{Inspiration, ItemId};
pub use query::Query;
pub use scout::Scout;
pub use source::{SourceId, SourceProfile};
