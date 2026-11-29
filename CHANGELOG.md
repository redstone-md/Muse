# Changelog

## 0.1.1

- Several muse processes (one per MCP client session) now share one Chrome per profile
  instead of breaking each other's tabs
- Grid sites search without filler terms ("concept art", "references", "inspiration"...),
  which pulled Behance, Dribbble and Are.na toward unrelated projects
- Promoted Dribbble shots no longer show up in results
- Single-page grids (ArtStation) get time to render instead of returning nothing
- A tab that dies mid-run is retried once
- A busy Chrome profile gets a clear error instead of a websocket message
- Search reports which sites answered with no matches

## 0.1.0

First release.

- MCP server over stdio with `search`, `expand`, `view`, `board`, `login` and `sources` tools
- Sources: Pinterest, Behance, Dribbble, ArtStation, Are.na, Cosmos, Savee
- Numbered contact sheets that match the result list
- Full-size image URLs for each CDN, plus a disk cache
- Moodboards with `board.jpg`, `board.md` (links and credits) and full images
- Separate Chrome profile for site logins
- `muse` CLI: `serve`, `login`, `search`, `sources`
- `inspo` agent skill
