//! Browser-driven adapters that implement [`crate::domain::Scout`] for each site.

mod browser;
mod hires;
mod script;
mod sites;

pub use browser::Chromium;
pub use sites::{ProjectReader, scouts};
