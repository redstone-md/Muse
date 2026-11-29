# Contributing

Thanks for helping. Most contributions fall into one of three kinds.

## A source broke

Sites change their markup. To fix a source:

1. Reproduce it: `MUSE_LOG=muse=debug muse search "your query" -s <source> -n 6`
2. Open the search page in Chrome, find a result card in DevTools, and check:
   - `anchor`: a CSS selector that matches one element per result (usually its link)
   - `image`: the selector for the artwork image inside the card
   - `depth`: how many parent levels to climb from the anchor to find the image
3. Update the entry in `GridLayout::of` in [`src/scrape/sites.rs`](src/scrape/sites.rs).
4. If the CDN serves larger sizes, add a rule to [`src/scrape/hires.rs`](src/scrape/hires.rs).

Please include a before/after contact sheet in the PR. You'll find it under
`~/.muse/cache/sheets/`.

## A new source

Add a variant to `SourceId` in [`src/domain/source.rs`](src/domain/source.rs) with its
profile (key, id prefix, URLs, what it's good for), then a `GridLayout` entry. If the
site has no usable grid, implement the `Scout` trait directly, the way `PinterestSite` does.

## Code

- `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test` must pass.
- Keep the layers apart: `domain` knows nothing about Chrome or MCP, `app` holds the use
  cases, and `mcp.rs`/`main.rs` stay thin.
- No `unwrap`/`expect` outside tests. Return a typed `MuseError`.
- Tests guard behaviour that would be easy to break by accident. The project keeps the
  suite small on purpose, so a PR doesn't need a test for every line.
- One logical change per commit, in [Conventional Commits](https://www.conventionalcommits.org) style
  (`fix(scrape): ...`, `feat(app): ...`).
