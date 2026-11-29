use url::Url;

use crate::domain::SourceId;

/// Rewrites a CDN thumbnail URL into the biggest variant the site serves,
/// leaving it alone when no rule is known.
pub fn full_size(source: SourceId, raw: &str) -> String {
    let Ok(mut url) = Url::parse(raw) else { return raw.to_owned() };
    match source {
        SourceId::Behance => return raw.replace("/max_808_webp/", "/max_808/"),
        SourceId::ArtStation => {
            if raw.contains("/assets/images/") || raw.contains("/assets/covers/") {
                return replace_size_segment(raw, &["smaller_square", "small_square", "small", "medium"], "large");
            }
        }
        SourceId::Dribbble => set_query(&mut url, &[("resize", "1600x1200"), ("vertical", "center")]),
        SourceId::Cosmos => set_query(&mut url, &[("format", "jpeg"), ("w", "1600")]),
        SourceId::Pinterest => {
            return replace_size_segment(raw, &["170x", "236x", "474x", "736x"], "originals");
        }
        SourceId::Arena | SourceId::Savee => {}
    }
    url.into()
}

fn replace_size_segment(raw: &str, from: &[&str], to: &str) -> String {
    for size in from {
        let needle = format!("/{size}/");
        if raw.contains(&needle) {
            return raw.replacen(&needle, &format!("/{to}/"), 1);
        }
    }
    raw.to_owned()
}

fn set_query(url: &mut Url, pairs: &[(&str, &str)]) {
    let keep: Vec<(String, String)> = url
        .query_pairs()
        .filter(|(k, _)| !pairs.iter().any(|(p, _)| p == k))
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    let mut q = url.query_pairs_mut();
    q.clear();
    for (k, v) in &keep {
        q.append_pair(k, v);
    }
    for (k, v) in pairs {
        q.append_pair(k, v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upgrades_known_cdns() {
        assert_eq!(
            full_size(
                SourceId::ArtStation,
                "https://cdna.artstation.com/p/assets/images/images/085/683/878/smaller_square/a.jpg?1"
            ),
            "https://cdna.artstation.com/p/assets/images/images/085/683/878/large/a.jpg?1"
        );
        assert_eq!(
            full_size(SourceId::Dribbble, "https://cdn.dribbble.com/u/f.jpg?resize=420x&vertical=center"),
            "https://cdn.dribbble.com/u/f.jpg?resize=1600x1200&vertical=center"
        );
        assert_eq!(
            full_size(SourceId::Pinterest, "https://i.pinimg.com/236x/fa/3e/x.jpg"),
            "https://i.pinimg.com/originals/fa/3e/x.jpg"
        );
        assert_eq!(full_size(SourceId::Arena, "not a url"), "not a url");
    }
}
