use std::fmt;
use std::str::FromStr;

/// A site Muse can search. All per-site facts live in [`SourceId::profile`],
/// so adding a site means adding one variant and one profile entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SourceId {
    Pinterest,
    Behance,
    Dribbble,
    ArtStation,
    Arena,
    Cosmos,
    Savee,
}

/// Static description of a site.
#[derive(Debug, Clone, Copy)]
pub struct SourceProfile {
    pub key: &'static str,
    pub prefix: &'static str,
    pub label: &'static str,
    pub home: &'static str,
    pub login: &'static str,
    pub needs_login: bool,
    pub good_for: &'static str,
}

impl SourceId {
    pub const ALL: [SourceId; 7] = [
        Self::Pinterest,
        Self::Behance,
        Self::Dribbble,
        Self::ArtStation,
        Self::Arena,
        Self::Cosmos,
        Self::Savee,
    ];

    pub const fn profile(self) -> SourceProfile {
        match self {
            Self::Pinterest => SourceProfile {
                key: "pinterest",
                prefix: "pin",
                label: "Pinterest",
                home: "https://www.pinterest.com/",
                login: "https://www.pinterest.com/login/",
                needs_login: false,
                good_for: "broad moodboards, any topic; more results when logged in",
            },
            Self::Behance => SourceProfile {
                key: "behance",
                prefix: "be",
                label: "Behance",
                home: "https://www.behance.net/",
                login: "https://www.behance.net/",
                needs_login: false,
                good_for: "full case studies: branding, UI, 3D, illustration, packaging",
            },
            Self::Dribbble => SourceProfile {
                key: "dribbble",
                prefix: "dr",
                label: "Dribbble",
                home: "https://dribbble.com/",
                login: "https://dribbble.com/session/new",
                needs_login: false,
                good_for: "UI shots, icons, logos, small illustration",
            },
            Self::ArtStation => SourceProfile {
                key: "artstation",
                prefix: "as",
                label: "ArtStation",
                home: "https://www.artstation.com/",
                login: "https://www.artstation.com/users/sign_in",
                needs_login: false,
                good_for: "game concept art: environments, characters, props, VFX",
            },
            Self::Arena => SourceProfile {
                key: "arena",
                prefix: "ar",
                label: "Are.na",
                home: "https://www.are.na/",
                login: "https://www.are.na/log_in",
                needs_login: false,
                good_for: "curated references, art direction, typography, odd finds",
            },
            Self::Cosmos => SourceProfile {
                key: "cosmos",
                prefix: "co",
                label: "Cosmos",
                home: "https://www.cosmos.so/",
                login: "https://www.cosmos.so/login",
                needs_login: false,
                good_for: "designer moodboards, photography, brand and UI mood",
            },
            Self::Savee => SourceProfile {
                key: "savee",
                prefix: "sv",
                label: "Savee",
                home: "https://savee.com/",
                login: "https://savee.com/login/",
                needs_login: true,
                good_for: "designer-saved visuals, high taste filter; login required",
            },
        }
    }

    pub fn key(self) -> &'static str {
        self.profile().key
    }

    pub fn prefix(self) -> &'static str {
        self.profile().prefix
    }

    /// Sites searched when the caller names none: everything that works anonymously.
    pub fn defaults() -> Vec<SourceId> {
        Self::ALL.into_iter().filter(|s| !s.profile().needs_login).collect()
    }

    pub fn from_prefix(prefix: &str) -> Option<SourceId> {
        Self::ALL.into_iter().find(|s| s.prefix() == prefix)
    }

    /// Parses a caller-supplied list; empty means [`SourceId::defaults`].
    pub fn parse_list<S: AsRef<str>>(raw: &[S]) -> crate::error::Result<Vec<SourceId>> {
        if raw.is_empty() {
            return Ok(Self::defaults());
        }
        let mut out = Vec::new();
        for name in raw {
            let id: SourceId = name.as_ref().parse().map_err(crate::error::MuseError::Invalid)?;
            if !out.contains(&id) {
                out.push(id);
            }
        }
        Ok(out)
    }
}

impl fmt::Display for SourceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.profile().label)
    }
}

impl FromStr for SourceId {
    type Err = String;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        let norm: String = raw
            .chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .map(|c| c.to_ascii_lowercase())
            .collect();
        Self::ALL
            .into_iter()
            .find(|s| {
                let p = s.profile();
                norm == p.key || norm == p.prefix || norm == p.label.to_ascii_lowercase().replace('.', "")
            })
            .ok_or_else(|| {
                let known: Vec<_> = Self::ALL.iter().map(|s| s.key()).collect();
                format!("unknown source `{raw}`; known: {}", known.join(", "))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_keys_labels_and_prefixes() {
        assert_eq!("Are.na".parse(), Ok(SourceId::Arena));
        assert_eq!("ArtStation".parse(), Ok(SourceId::ArtStation));
        assert_eq!("pin".parse(), Ok(SourceId::Pinterest));
        assert!("deviantart".parse::<SourceId>().is_err());
    }

    #[test]
    fn prefixes_are_unique() {
        for a in SourceId::ALL {
            assert_eq!(SourceId::from_prefix(a.prefix()), Some(a));
        }
    }
}
