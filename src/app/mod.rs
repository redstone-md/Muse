//! Use cases: search sites, open a project, look at images, save boards, log in.

mod catalog;
mod gallery;
mod naming;
mod search;

use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};

use crate::config::Settings;
use crate::domain::{Scout, SourceId};
use crate::error::Result;
use crate::media::ImageStore;
use crate::scrape::{Chromium, ProjectReader, scouts};

pub use gallery::{Board, Viewed};
pub use search::{SearchReport, SheetPage};

use catalog::Catalog;

const CATALOG_CAPACITY: usize = 5000;

/// Application service behind every entry point (MCP tools and CLI).
pub struct Muse {
    scouts: Vec<Arc<dyn Scout>>,
    reader: ProjectReader,
    chromium: Arc<Chromium>,
    images: ImageStore,
    catalog: Mutex<Catalog>,
    sheets_dir: PathBuf,
    boards_dir: PathBuf,
}

impl Muse {
    pub fn new(settings: &Settings) -> Result<Self> {
        let paths = settings.paths();
        let chromium = Arc::new(Chromium::new(settings.chrome(), paths.profile()));
        Ok(Self {
            scouts: scouts(&chromium),
            reader: ProjectReader::new(chromium.clone()),
            images: ImageStore::new(paths.cache())?,
            chromium,
            catalog: Mutex::new(Catalog::new(CATALOG_CAPACITY)),
            sheets_dir: paths.cache().join("sheets"),
            boards_dir: paths.boards().to_path_buf(),
        })
    }

    /// Opens a visible browser window on the site's login page and waits for it to close.
    pub async fn login(&self, source: SourceId) -> Result<()> {
        self.chromium.interactive(source.profile().login).await
    }

    pub async fn shutdown(&self) {
        self.chromium.shutdown().await;
    }

    fn catalog(&self) -> MutexGuard<'_, Catalog> {
        self.catalog.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}
