use std::sync::Arc;

use futures::future::BoxFuture;

use super::browser::{Chromium, ScriptRun};
use super::hires::full_size;
use super::script::{GridSpec, Script};
use crate::domain::{Finding, Query, Scout, SourceId};
use crate::error::{MuseError, Result};

const LOGIN_MARKERS: [&str; 4] = ["/login", "/log_in", "/sign_in", "/session/new"];

/// Where a site's search grid lives and which elements are its result cards.
#[derive(Debug, Clone, Copy)]
struct GridLayout {
    search: fn(&Query) -> String,
    anchor: &'static str,
    image: &'static str,
    depth: u8,
    fallback: bool,
    strip_query: bool,
}

impl GridLayout {
    fn of(source: SourceId) -> Option<Self> {
        let layout =
            |search, anchor, depth| Self { search, anchor, image: "img", depth, fallback: false, strip_query: false };
        Some(match source {
            SourceId::Pinterest => return None,
            SourceId::Behance => Self {
                strip_query: true,
                ..layout(
                    |q| format!("https://www.behance.net/search/projects?search={}", q.encoded()),
                    "a[href*=\"/gallery/\"]",
                    4,
                )
            },
            // Promoted shots link with absolute URLs; organic results are relative.
            SourceId::Dribbble => {
                layout(|q| format!("https://dribbble.com/search/{}", q.encoded()), "a[href^=\"/shots/\"]", 4)
            }
            SourceId::ArtStation => Self {
                image: "img.gallery-grid-background-image",
                ..layout(
                    |q| format!("https://www.artstation.com/search?sort_by=relevance&query={}", q.encoded()),
                    "a.gallery-grid-link",
                    0,
                )
            },
            SourceId::Arena => {
                layout(|q| format!("https://www.are.na/search/{}", q.encoded()), "a[href^=\"/block/\"]", 0)
            }
            SourceId::Cosmos => Self {
                image: "img[src*=\"cdn.cosmos.so\"]",
                ..layout(|q| format!("https://www.cosmos.so/search/elements/{}", q.encoded()), "button, a", 0)
            },
            SourceId::Savee => Self {
                fallback: true,
                ..layout(|q| format!("https://savee.com/search/?q={}", q.encoded()), "a[href*=\"/i/\"]", 3)
            },
        })
    }

    fn spec(&self, limit: usize) -> GridSpec {
        GridSpec {
            anchor: self.anchor,
            image: self.image,
            depth: self.depth,
            min_width: 120,
            rounds: (limit / 6).clamp(3, 14) as u32,
            pause_ms: 1100,
            fallback: self.fallback,
            limit,
            strip_query: self.strip_query,
            page_link: None,
        }
    }
}

/// Shared post-processing for every adapter: login-wall detection and full-size URLs.
fn finish(source: SourceId, run: ScriptRun<Vec<Finding>>) -> Result<Vec<Finding>> {
    let walled = LOGIN_MARKERS.iter().any(|m| run.final_url.contains(m));
    if walled || (run.value.is_empty() && source.profile().needs_login) {
        return Err(MuseError::LoginRequired { site: source });
    }
    Ok(run.value.into_iter().map(|f| f.with_image_url(|u| full_size(source, u))).collect())
}

/// Adapter for sites whose search results are a scrollable grid of cards.
pub struct GridSite {
    source: SourceId,
    layout: GridLayout,
    chromium: Arc<Chromium>,
}

impl Scout for GridSite {
    fn source(&self) -> SourceId {
        self.source
    }

    fn search<'a>(&'a self, query: &'a Query, limit: usize) -> BoxFuture<'a, Result<Vec<Finding>>> {
        Box::pin(async move {
            // Grid sites rank by loose keyword overlap and drift on filler words.
            let url = (self.layout.search)(&query.essential());
            let run = self.chromium.run_script(&url, &Script::grid(&self.layout.spec(limit))).await?;
            finish(self.source, run)
        })
    }
}

/// Pinterest's grid hides pins from anonymous visitors, but its own search resource
/// answers from the home page, with or without a session.
pub struct PinterestSite {
    chromium: Arc<Chromium>,
}

impl Scout for PinterestSite {
    fn source(&self) -> SourceId {
        SourceId::Pinterest
    }

    fn search<'a>(&'a self, query: &'a Query, limit: usize) -> BoxFuture<'a, Result<Vec<Finding>>> {
        Box::pin(async move {
            let home = SourceId::Pinterest.profile().home;
            let run = self.chromium.run_script(home, &Script::pinterest(query.as_str(), limit)).await?;
            finish(SourceId::Pinterest, run)
        })
    }
}

/// Builds one adapter per site, all sharing the same browser.
pub fn scouts(chromium: &Arc<Chromium>) -> Vec<Arc<dyn Scout>> {
    SourceId::ALL
        .into_iter()
        .map(|source| -> Arc<dyn Scout> {
            match GridLayout::of(source) {
                Some(layout) => Arc::new(GridSite { source, layout, chromium: chromium.clone() }),
                None => Arc::new(PinterestSite { chromium: chromium.clone() }),
            }
        })
        .collect()
}

/// Reads every large image on one project or pin page (a Behance case study,
/// an ArtStation artwork, a Dribbble shot).
pub struct ProjectReader {
    chromium: Arc<Chromium>,
}

impl ProjectReader {
    pub fn new(chromium: Arc<Chromium>) -> Self {
        Self { chromium }
    }

    pub async fn read(&self, source: SourceId, page_url: &str, limit: usize) -> Result<Vec<Finding>> {
        let spec = GridSpec {
            anchor: "img",
            image: "img",
            depth: 0,
            min_width: 400,
            rounds: 10,
            pause_ms: 900,
            fallback: false,
            limit,
            strip_query: false,
            page_link: Some(page_url.to_owned()),
        };
        let run = self.chromium.run_script(page_url, &Script::grid(&spec)).await?;
        finish(source, run)
    }
}
