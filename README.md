# Muse

An MCP server for design and concept-art references. Muse searches Pinterest, Behance,
Dribbble, ArtStation, Are.na, Cosmos and Savee in a headless Chrome, then returns
numbered contact sheets that a model can see. From there it can open a project,
view images at full size and save moodboards.

## Install

You need Rust and Google Chrome (or Chromium).

```sh
cargo install --path .
claude mcp add --scope user muse -- muse serve
```

Copy `skill/inspo` into your skills folder (`~/.claude/skills/inspo`) so the agent
knows when and how to use the tools.

## Login

Pinterest gives more results when you're signed in. Savee needs a login before it
works at all. Muse uses its own browser profile, so your normal browser isn't touched:

```sh
muse login pinterest
muse login savee
```

Sign in, close the window, and the session is kept.

## Tools

| tool | what it does |
|---|---|
| `search` | Searches several sites in parallel and returns a list plus contact sheets |
| `expand` | Opens a result's page and collects every image on it |
| `view` | Shows up to 6 results at full resolution |
| `board` | Saves a moodboard folder: `board.jpg`, `board.md` with links, and full images |
| `login` | Opens a sign-in window for a site |
| `sources` | Lists the sources and what each one is good for |

## CLI

```sh
muse search "brutalist dashboard dark" -s dribbble,behance -n 10
muse sources
```

## Settings

| env | default | meaning |
|---|---|---|
| `MUSE_HOME` | `~/.muse` | browser profile, image cache, sheets, boards |
| `MUSE_CHROME` | auto | path to the Chrome binary |
| `MUSE_LOG` | `warn` | log filter, written to stderr |

## Notes

Muse reads the public search pages the way a browser does. Site layouts change, so
selectors may need updates (`src/scrape/sites.rs`, `src/scrape/js/`). Use what you
find as reference, and credit the authors. `board.md` keeps the links for that.

## License

MIT
