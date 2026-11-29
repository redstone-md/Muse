use std::fmt::Write as _;
use std::path::PathBuf;

use image::DynamicImage;

use super::Muse;
use super::naming::{slug, stamp};
use crate::domain::Inspiration;
use crate::error::{MuseError, Result};
use crate::media::{ContactSheet, Picture};

const MAX_VIEW: usize = 6;
const MAX_BOARD: usize = 60;
const INLINE_SIDE: u32 = 1568;
const SAVED_SIDE: u32 = 2400;
const BOARD_CELL: u32 = 460;
const BOARD_COLUMNS: u32 = 4;

/// One image shown at full detail, plus where its copy was saved.
pub struct Viewed {
    pub item: Inspiration,
    pub picture: Picture,
    pub path: PathBuf,
}

/// A saved moodboard folder: sheet, numbered full images and a link list.
pub struct Board {
    pub dir: PathBuf,
    pub sheet: Picture,
    pub items: Vec<Inspiration>,
}

impl Muse {
    /// Full-size look at a few items.
    pub async fn view<S: AsRef<str>>(&self, ids: &[S]) -> Result<Vec<Viewed>> {
        let items = self.pick(ids, MAX_VIEW)?;
        let full = self.download_full(&items).await;
        let mut out = Vec::new();
        for (item, img) in items.into_iter().zip(full) {
            let Some(img) = img else { continue };
            let path = self.sheets_dir.join("views").join(format!("{}.jpg", item.id()));
            Picture::encode(&img, SAVED_SIDE)?.save(&path)?;
            out.push(Viewed { picture: Picture::encode(&img, INLINE_SIDE)?, item, path });
        }
        if out.is_empty() {
            return Err(MuseError::Invalid("none of the images could be downloaded".into()));
        }
        Ok(out)
    }

    /// Saves the chosen items as a moodboard folder under `~/.muse/boards`.
    pub async fn board<S: AsRef<str>>(&self, name: &str, ids: &[S], notes: Option<&str>) -> Result<Board> {
        let items = self.pick(ids, MAX_BOARD)?;
        let dir = self.boards_dir.join(format!("{}-{}", slug(name), stamp()));
        let full = self.download_full(&items).await;
        for (n, (item, img)) in items.iter().zip(&full).enumerate() {
            if let Some(img) = img {
                Picture::encode(img, SAVED_SIDE)?.save(&dir.join(format!("{:02}-{}.jpg", n + 1, item.id())))?;
            }
        }
        let canvas = ContactSheet::for_count(items.len(), BOARD_CELL, BOARD_COLUMNS).render(&full, 1);
        let sheet = Picture::encode(&canvas.into(), 2400)?;
        sheet.save(&dir.join("board.jpg"))?;
        std::fs::write(dir.join("board.md"), Self::manifest(name, notes, &items))?;
        Ok(Board { dir, sheet, items })
    }

    fn pick<S: AsRef<str>>(&self, ids: &[S], max: usize) -> Result<Vec<Inspiration>> {
        if ids.is_empty() || ids.len() > max {
            return Err(MuseError::Invalid(format!("pass between 1 and {max} ids")));
        }
        self.catalog().resolve(ids)
    }

    async fn download_full(&self, items: &[Inspiration]) -> Vec<Option<DynamicImage>> {
        let full = self.download(items, |f| f.image_url()).await;
        let missing: Vec<_> =
            items.iter().zip(&full).filter(|(_, img)| img.is_none()).map(|(i, _)| i.clone()).collect();
        let mut thumbs = self.download(&missing, |f| f.thumb_url()).await.into_iter();
        full.into_iter().map(|img| img.or_else(|| thumbs.next().flatten())).collect()
    }

    fn manifest(name: &str, notes: Option<&str>, items: &[Inspiration]) -> String {
        let mut md = format!("# {name}\n\n");
        if let Some(notes) = notes.filter(|n| !n.trim().is_empty()) {
            let _ = writeln!(md, "{}\n", notes.trim());
        }
        md.push_str("![board](board.jpg)\n\n| # | id | source | title | link |\n|---|---|---|---|---|\n");
        for (n, item) in items.iter().enumerate() {
            let f = item.finding();
            let title = f.title().replace('|', "/");
            let by = f.author().map(|a| format!(" ({a})")).unwrap_or_default();
            let link = f.page_url().unwrap_or(f.image_url());
            let _ = writeln!(md, "| {} | {} | {} | {title}{by} | {link} |", n + 1, item.id(), item.source());
        }
        md
    }
}
