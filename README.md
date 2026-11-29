<p align="center">
  <img src="assets/banner.svg" alt="muse: design and concept-art references your agent can see" width="100%">
</p>

<p align="center">
  <a href="https://github.com/redstone-md/Muse/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/redstone-md/Muse/ci.yml?branch=main&style=flat-square&label=ci" alt="CI"></a>
  <a href="https://github.com/redstone-md/Muse/releases"><img src="https://img.shields.io/github/v/release/redstone-md/Muse?style=flat-square&color=ff5a36" alt="Release"></a>
  <img src="https://img.shields.io/badge/rust-2024-dea584?style=flat-square&logo=rust&logoColor=white" alt="Rust 2024">
  <img src="https://img.shields.io/badge/MCP-stdio-6e56cf?style=flat-square" alt="MCP">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-3f3f46?style=flat-square" alt="MIT"></a>
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#tools">Tools</a> ·
  <a href="#sources">Sources</a> ·
  <a href="#the-inspo-skill">Skill</a> ·
  <a href="#how-it-works">How it works</a>
</p>

---

Muse is an [MCP](https://modelcontextprotocol.io) server that goes looking for visual
references on Pinterest, Behance, Dribbble, ArtStation, Are.na, Cosmos and Savee.
Results come back as **numbered contact sheets**, so the model looks at the pictures
instead of guessing from titles. It can open a whole project, pull single images at
full size, and save the keepers as a moodboard with links back to every author.

Ask your agent for "references for a frozen dwarven forge" or "dark fintech dashboards"
and it searches several sites at once, reads the sheets, digs into the good hits and
tells you what it found.

<p align="center">
  <img src="assets/flow.svg" alt="search, sheet, expand and view, board" width="100%">
</p>

## Install

You need **Google Chrome** (or Chromium) and, to build from source, **Rust 1.88+**.

**Prebuilt binary.** Grab `muse` for your OS from
[Releases](https://github.com/redstone-md/Muse/releases) and put it on your `PATH`.

**From source:**

```sh
cargo install --git https://github.com/redstone-md/Muse
```

**Register it with your MCP client.** For Claude Code:

```sh
claude mcp add --scope user muse -- muse serve
```

For other clients, use this generic stdio config:

```json
{
  "mcpServers": {
    "muse": { "command": "muse", "args": ["serve"] }
  }
}
```

### Sign in (optional)

Pinterest returns more results with an account, and Savee needs one. Muse keeps its
**own browser profile**, so your everyday browser and its cookies stay untouched:

```sh
muse login pinterest
muse login savee
```

A normal Chrome window opens. Sign in, close it, and the session is saved for headless use.

## Tools

| Tool | What it does |
|---|---|
| `search` | Searches the chosen sites in parallel. Returns a numbered list with ids such as `be-3` or `pin-12`, plus contact sheets whose tile numbers match the list. |
| `expand` | Opens one result's page (a Behance project, ArtStation artwork or Dribbble shot) and collects every image on it as new ids. |
| `view` | Up to 6 results at full resolution, for studying rendering, type and palette. |
| `board` | Saves a moodboard folder: `board.jpg`, `board.md` with links and credits, and the full-size images. |
| `login` | Opens a sign-in window for a site and returns once it's closed. |
| `sources` | Lists the sources and what each one is good for. |

Results from different sites are interleaved, so no single site floods the top. If one
site fails or wants a login, the others still return and the error is reported for that
site alone.

## Sources

| Source | Prefix | Best for | Default |
|---|---|---|:---:|
| Pinterest | `pin` | broad moodboards, photography, textures, anything | ✓ |
| Behance | `be` | full case studies: branding, UI, 3D, packaging, illustration | ✓ |
| Dribbble | `dr` | UI shots, icons, logos, small illustration | ✓ |
| ArtStation | `as` | game concept art: environments, characters, props, VFX | ✓ |
| Are.na | `ar` | curated references, art direction, typography, odd finds | ✓ |
| Cosmos | `co` | designer moodboards, photography, fashion, minimal aesthetics | ✓ |
| Savee | `sv` | high-taste saved visuals (needs `muse login savee`) | |

Images are upgraded to the largest size each CDN serves before you `view` or `board` them.

## The inspo skill

[`skill/inspo/SKILL.md`](skill/inspo/SKILL.md) teaches an agent to use Muse well: how to
phrase queries like a designer tags work, which site fits which job, running several
angled searches, reading sheets critically, and turning picks into a board with a short
synthesis. For Claude Code:

```sh
git clone https://github.com/redstone-md/Muse
cp -r Muse/skill/inspo ~/.claude/skills/
```

## CLI

The same features work from a terminal, which helps when debugging selectors:

```sh
muse search "brutalist dashboard dark" -s dribbble,behance -n 10
muse sources
```

## Configuration

| Variable | Default | Meaning |
|---|---|---|
| `MUSE_HOME` | `~/.muse` | browser profile, image cache, contact sheets and boards |
| `MUSE_CHROME` | auto-detect | path to the Chrome or Chromium binary |
| `MUSE_LOG` | `warn` | log filter (`muse=debug` for detail); logs go to stderr |

```
~/.muse/
├── profile/          separate Chrome profile with your logins
├── cache/images/     downloaded images, keyed by URL hash
├── cache/sheets/     every contact sheet and viewed image
└── boards/<name>/    board.jpg, board.md, 01-be-3.jpg, ...
```

## How it works

Muse drives a headless Chrome through the DevTools protocol, the same way you'd scroll
a search page yourself. Each site has a small layout entry: which elements are result
cards and which image inside them is the artwork. One shared script scrolls the grid
and collects cards. Pinterest goes through the JSON endpoint its own web app uses. The
images are then downloaded, cached and laid out on a grid with pixel-font numbers, so
the agent can say "tiles 4, 9 and 17" and mean exact items.

```
src/
├── domain/   sources, queries, findings, item ids, the Scout port
├── scrape/   Chrome session, per-site layouts, page scripts, full-size URL rules
├── media/    image cache, JPEG encoding, numbered contact sheets
├── app/      use cases: search, expand, view, board, login
├── mcp.rs    MCP tools over stdio
└── main.rs   CLI
```

Site markup changes now and then. When a source starts returning nothing or the
wrong images, the fix is usually one selector in
[`src/scrape/sites.rs`](src/scrape/sites.rs). See [CONTRIBUTING](CONTRIBUTING.md).

## Using references responsibly

Muse is for finding direction: palettes, shape language, composition, layout rhythm.
It isn't meant for copying someone's work. Every board keeps the source link and
author for each image, so credit is one click away. Muse reads public pages at a
human pace, one search at a time. Respect each site's terms when you use it.

## License

[MIT](LICENSE) © redstone-md
