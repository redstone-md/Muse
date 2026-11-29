use serde::Deserialize;

/// One raw result as a site adapter reports it, before it gets an id.
#[derive(Debug, Clone, Deserialize)]
pub struct Finding {
    page_url: Option<String>,
    image_url: String,
    thumb_url: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    author: Option<String>,
}

impl Finding {
    #[cfg(test)]
    pub fn new(page_url: Option<String>, image_url: String, thumb_url: String, title: String) -> Self {
        Self { page_url, image_url, thumb_url, title, author: None }
    }

    /// Identity used to merge duplicates across scroll rounds and searches.
    pub fn key(&self) -> &str {
        self.page_url.as_deref().unwrap_or(&self.image_url)
    }

    pub fn page_url(&self) -> Option<&str> {
        self.page_url.as_deref()
    }

    pub fn image_url(&self) -> &str {
        &self.image_url
    }

    pub fn thumb_url(&self) -> &str {
        &self.thumb_url
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn author(&self) -> Option<&str> {
        self.author.as_deref()
    }

    /// Returns a copy whose full-size URL went through `rewrite`.
    pub fn with_image_url(mut self, rewrite: impl FnOnce(&str) -> String) -> Self {
        self.image_url = rewrite(&self.image_url);
        self
    }
}
