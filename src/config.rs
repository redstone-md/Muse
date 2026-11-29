use std::path::{Path, PathBuf};

use crate::error::{MuseError, Result};

/// Directory layout under `MUSE_HOME` (default `~/.muse`). One place decides
/// where the browser profile, the image cache and saved boards live.
#[derive(Debug, Clone)]
pub struct Paths {
    profile: PathBuf,
    cache: PathBuf,
    boards: PathBuf,
}

impl Paths {
    pub fn under(home: &Path) -> Result<Self> {
        let paths = Self {
            profile: home.join("profile"),
            cache: home.join("cache"),
            boards: home.join("boards"),
        };
        for dir in [&paths.profile, &paths.cache, &paths.boards] {
            std::fs::create_dir_all(dir)?;
        }
        Ok(paths)
    }

    pub fn profile(&self) -> &Path {
        &self.profile
    }

    pub fn cache(&self) -> &Path {
        &self.cache
    }

    pub fn boards(&self) -> &Path {
        &self.boards
    }
}

/// Runtime settings read once from the environment.
#[derive(Debug, Clone)]
pub struct Settings {
    paths: Paths,
    chrome: Option<PathBuf>,
}

impl Settings {
    pub fn from_env() -> Result<Self> {
        let home = match std::env::var_os("MUSE_HOME") {
            Some(dir) => PathBuf::from(dir),
            None => dirs::home_dir()
                .ok_or_else(|| MuseError::Invalid("no home directory; set MUSE_HOME".into()))?
                .join(".muse"),
        };
        let chrome = std::env::var_os("MUSE_CHROME").map(PathBuf::from);
        Ok(Self { paths: Paths::under(&home)?, chrome })
    }

    pub fn paths(&self) -> &Paths {
        &self.paths
    }

    /// Explicit browser binary; `None` lets chromiumoxide find an installed Chrome.
    pub fn chrome(&self) -> Option<&Path> {
        self.chrome.as_deref()
    }
}
