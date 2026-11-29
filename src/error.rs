use crate::domain::SourceId;

/// Every failure Muse can report, typed so the MCP layer can tell user mistakes
/// (bad input, missing login) from infrastructure faults.
#[derive(Debug, thiserror::Error)]
pub enum MuseError {
    #[error("invalid input: {0}")]
    Invalid(String),
    #[error("unknown item id `{0}`; ids come from a previous search or expand")]
    UnknownItem(String),
    #[error("{site} wants a login: call the `login` tool with source=\"{}\"", site.key())]
    LoginRequired { site: SourceId },
    #[error("browser: {0}")]
    Browser(String),
    #[error("network: {0}")]
    Network(#[from] reqwest::Error),
    #[error("image: {0}")]
    Image(#[from] image::ImageError),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("unexpected page data: {0}")]
    Parse(#[from] serde_json::Error),
}

impl From<chromiumoxide::error::CdpError> for MuseError {
    fn from(err: chromiumoxide::error::CdpError) -> Self {
        Self::Browser(err.to_string())
    }
}

impl MuseError {
    /// True when the caller can fix the problem by changing the request.
    pub fn is_caller_fault(&self) -> bool {
        matches!(self, Self::Invalid(_) | Self::UnknownItem(_) | Self::LoginRequired { .. })
    }
}

pub type Result<T> = std::result::Result<T, MuseError>;
