use std::path::PathBuf;

use futures::StreamExt;
use futures::future::join_all;

use super::Muse;
use super::naming::{slug, stamp};
use crate::domain::{Finding, Inspiration, ItemId, Query, SourceId};
use crate::error::{MuseError, Result};
use crate::media::{ContactSheet, Picture};

const MAX_PER_SOURCE: usize = 40;
const TILES_PER_SHEET: usize = 30;
const SHEET_CELL: u32 = 300;
const SHEET_COLUMNS: u32 = 6;
const SHEET_MAX_SIDE: u32 = 2000;
const DOWNLOADS_IN_FLIGHT: usize = 8;

/// One numbered contact sheet: tile `first + i` shows `ids[i]`.
pub struct SheetPage {
    pub picture: Picture,
    pub path: PathBuf,
    pub first: usize,
    pub ids: Vec<ItemId>,
}

pub struct SearchReport {
    pub items: Vec<Inspiration>,
    pub failures: Vec<(SourceId, MuseError)>,
    /// Sites that answered but had nothing for this query.
    pub empty: Vec<SourceId>,
    pub sheets: Vec<SheetPage>,
}

impl Muse {
    /// Searches the chosen sites in parallel, interleaves their results so no site
    /// dominates the top, and renders numbered contact sheets of the thumbnails.
    pub async fn search(
        &self,
        query: &Query,
        sources: &[SourceId],
        per_source: usize,
        sheets: bool,
    ) -> Result<SearchReport> {
        let limit = per_source.clamp(1, MAX_PER_SOURCE);
        let chosen: Vec<_> = self.scouts.iter().filter(|s| sources.contains(&s.source())).collect();
        if chosen.is_empty() {
            return Err(MuseError::Invalid("no sources selected".into()));
        }
        let runs = join_all(chosen.iter().map(|s| async move { (s.source(), s.search(query, limit).await) })).await;

        let mut lanes = Vec::new();
        let mut failures = Vec::new();
        let mut empty = Vec::new();
        for (source, run) in runs {
            match run {
                Ok(found) if found.is_empty() => empty.push(source),
                Ok(found) => lanes.push((source, found)),
                Err(err) => failures.push((source, err)),
            }
        }
        let items = self.admit_interleaved(lanes);
        let sheets = if sheets { self.sheets(&items, query.as_str()).await? } else { Vec::new() };
        Ok(SearchReport { items, failures, empty, sheets })
    }

    /// Opens one item's page and catalogs every large image on it.
    pub async fn expand(&self, id: &str, limit: usize) -> Result<(Inspiration, SearchReport)> {
        let parent = self.catalog().resolve(&[id])?.remove(0);
        let page = parent
            .finding()
            .page_url()
            .ok_or_else(|| MuseError::Invalid(format!("{id} has no page to open")))?
            .to_owned();
        let found = self.reader.read(parent.source(), &page, limit.clamp(1, MAX_PER_SOURCE)).await?;
        let items = self.admit_interleaved(vec![(parent.source(), found)]);
        let sheets = self.sheets(&items, &format!("{id}-project")).await?;
        Ok((parent, SearchReport { items, failures: Vec::new(), empty: Vec::new(), sheets }))
    }

    fn admit_interleaved(&self, mut lanes: Vec<(SourceId, Vec<Finding>)>) -> Vec<Inspiration> {
        let mut catalog = self.catalog();
        let mut out = Vec::new();
        let longest = lanes.iter().map(|(_, f)| f.len()).max().unwrap_or(0);
        for lane in &mut lanes {
            lane.1.reverse();
        }
        for _ in 0..longest {
            for (source, found) in &mut lanes {
                if let Some(f) = found.pop() {
                    out.push(catalog.admit(*source, f));
                }
            }
        }
        out
    }

    /// Thumbnails for `items`, split into pages of numbered tiles and saved to the cache.
    pub(super) async fn sheets(&self, items: &[Inspiration], label: &str) -> Result<Vec<SheetPage>> {
        let thumbs = self.download(items, |f| f.thumb_url()).await;
        let mut pages = Vec::new();
        let tag = format!("{}-{}", slug(label), stamp());
        for (page_no, (chunk, imgs)) in items.chunks(TILES_PER_SHEET).zip(thumbs.chunks(TILES_PER_SHEET)).enumerate() {
            let first = page_no * TILES_PER_SHEET + 1;
            let canvas = ContactSheet::for_count(chunk.len(), SHEET_CELL, SHEET_COLUMNS).render(imgs, first);
            let picture = Picture::encode(&canvas.into(), SHEET_MAX_SIDE)?;
            let path = self.sheets_dir.join(format!("{tag}-{}.jpg", page_no + 1));
            picture.save(&path)?;
            pages.push(SheetPage { picture, path, first, ids: chunk.iter().map(|i| i.id().clone()).collect() });
        }
        Ok(pages)
    }

    /// Fetches one image per item (URL picked by `pick`), keeping order; failures become `None`.
    pub(super) async fn download(
        &self,
        items: &[Inspiration],
        pick: fn(&Finding) -> &str,
    ) -> Vec<Option<image::DynamicImage>> {
        // Owned jobs keep the futures free of borrowed items, which keeps them `Send`.
        let jobs: Vec<(String, SourceId, ItemId)> =
            items.iter().map(|item| (pick(item.finding()).to_owned(), item.source(), item.id().clone())).collect();
        futures::stream::iter(jobs)
            .map(|(url, source, id)| async move {
                match self.images.image(&url, source.profile().home).await {
                    Ok(img) => Some(img),
                    Err(err) => {
                        tracing::debug!(%id, %err, "image download failed");
                        None
                    }
                }
            })
            .buffered(DOWNLOADS_IN_FLIGHT)
            .collect()
            .await
    }
}
