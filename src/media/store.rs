use std::path::{Path, PathBuf};
use std::time::Duration;

use image::DynamicImage;

use crate::error::{MuseError, Result};

const MAX_BYTES: usize = 30 * 1024 * 1024;
const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36";

/// Downloads images once and keeps the raw bytes on disk, keyed by URL hash.
pub struct ImageStore {
    http: reqwest::Client,
    dir: PathBuf,
}

impl ImageStore {
    pub fn new(cache: &Path) -> Result<Self> {
        let dir = cache.join("images");
        std::fs::create_dir_all(&dir)?;
        let http = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .timeout(Duration::from_secs(25))
            .build()?;
        Ok(Self { http, dir })
    }

    pub async fn image(&self, url: &str, referer: &str) -> Result<DynamicImage> {
        let bytes = self.bytes(url, referer).await?;
        let decoded = tokio::task::spawn_blocking(move || image::load_from_memory(&bytes))
            .await
            .map_err(|e| MuseError::Browser(format!("decoder task failed: {e}")))??;
        Ok(decoded)
    }

    async fn bytes(&self, url: &str, referer: &str) -> Result<Vec<u8>> {
        let path = self.dir.join(format!("{:016x}", fnv1a(url)));
        if let Ok(hit) = tokio::fs::read(&path).await {
            return Ok(hit);
        }
        let mut res = self.http.get(url).header(reqwest::header::REFERER, referer).send().await?.error_for_status()?;
        let mut body = Vec::new();
        while let Some(chunk) = res.chunk().await? {
            if body.len() + chunk.len() > MAX_BYTES {
                return Err(MuseError::Invalid(format!("image larger than {} MB: {url}", MAX_BYTES >> 20)));
            }
            body.extend_from_slice(&chunk);
        }
        tokio::fs::write(&path, &body).await?;
        Ok(body)
    }
}

/// Stable across builds, unlike `DefaultHasher`, so the cache survives upgrades.
fn fnv1a(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}
