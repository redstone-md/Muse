use serde::Serialize;

const GRID: &str = include_str!("js/grid.js");
const PINTEREST: &str = include_str!("js/pinterest.js");

/// Parameters for `grid.js`: which elements are result cards and how far to scroll.
#[derive(Debug, Clone, Serialize)]
pub struct GridSpec {
    pub anchor: &'static str,
    pub image: &'static str,
    pub depth: u8,
    pub min_width: u32,
    pub rounds: u32,
    pub pause_ms: u32,
    pub fallback: bool,
    pub limit: usize,
    /// Drop `?tracking=...` style queries from result links.
    pub strip_query: bool,
    /// Set when reading a single project page: every image links back to it.
    pub page_link: Option<String>,
}

#[derive(Debug, Serialize)]
struct PinterestSpec<'a> {
    query: &'a str,
    limit: usize,
    pages: u32,
}

/// Builds self-invoking page scripts from the bundled JS with JSON arguments,
/// so no caller ever splices strings into JavaScript by hand.
pub struct Script;

impl Script {
    pub fn grid(spec: &GridSpec) -> String {
        Self::call(GRID, spec)
    }

    pub fn pinterest(query: &str, limit: usize) -> String {
        let pages = limit.div_ceil(20).clamp(1, 6) as u32;
        Self::call(PINTEREST, &PinterestSpec { query, limit, pages })
    }

    fn call(body: &str, arg: &impl Serialize) -> String {
        let json = serde_json::to_string(arg).unwrap_or_else(|_| "{}".into());
        format!("({})({json})", body.trim())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_body_as_iife_with_escaped_json() {
        let js = Script::pinterest("a \"b\" </script>", 10);
        assert!(js.starts_with("(async (spec)"));
        assert!(js.ends_with(r#"({"query":"a \"b\" </script>","limit":10,"pages":1})"#));
    }
}
