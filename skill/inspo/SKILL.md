---
name: inspo
description: Find design and concept-art references on Pinterest, Behance, Dribbble, ArtStation, Are.na, Cosmos and Savee through the Muse MCP server, look at them, and save moodboards. Use whenever a task needs visual inspiration or references before designing - UI, game art, characters, environments, logos, branding, icons, posters, palettes - or when the user says "найди референсы", "вдохновение", "мудборд", "поищи на пинтересте/беханс", "moodboard", "references", "inspo".
---

# Inspo

Muse (MCP server `muse`) searches inspiration sites in a headless browser and returns
numbered contact sheets you can see. Look at the pictures, don't just read titles.

## Tools

| tool | use |
|---|---|
| `search` | query + optional `sources`, `per_source` (default 12, max 40). Returns a list with ids (`be-3`, `pin-12`) and sheet images; tile numbers match the list order. |
| `expand` | open one result's page (Behance project, ArtStation artwork, Dribbble shot, Are.na block) and get every image on it as new ids. |
| `view` | up to 6 ids at full resolution, for detail, rendering, type and palette. |
| `board` | save chosen ids as a folder in `~/.muse/boards/` with `board.jpg`, `board.md` (links and credits) and full images. |
| `login` | opens a browser window for the user to sign in (Pinterest for more results, Savee always). The call returns when they close it. |
| `sources` | list of sources and what each is good for. |

Ids live as long as the server runs. A new session needs a new search.

## Where to look

- **ArtStation** - game concept art: environments, characters, props, creatures, VFX, game UI. Best for anything game-art.
- **Behance** - full case studies: branding, UI/UX, packaging, 3D, illustration. `expand` shows the whole project.
- **Dribbble** - UI shots, icons, logos, small illustration, motion stills.
- **Pinterest** - broadest; mood, photography, textures, mixed references. Better after `login`.
- **Are.na** - curated and odd finds, art direction, typography, editorial.
- **Cosmos** - designer moodboards, photography, fashion, minimal aesthetics.
- **Savee** - high-taste saved visuals; needs `login` first, not searched by default.

Pick 2-4 fitting sources instead of all when the topic is clear: game environment ->
`artstation, pinterest`; app dashboard -> `dribbble, behance`; brand identity ->
`behance, cosmos, arena`. Leave `sources` empty for broad exploration.

## Workflow

1. **Write queries like a designer tags work.** Short English visual keywords, 2-5 words:
   subject + style + medium. `brutalist dashboard dark`, `dwarven forge concept art`,
   `cozy village isometric`, `retro futurism poster`. Translate non-English requests.
   Avoid sentences and abstract words ("beautiful", "cool").
2. **Run 2-3 angled searches**, not one. Vary subject, style, and mood:
   e.g. `ice cave environment`, `frozen ruins concept art`, `glacier light painting`.
3. **Read the sheets.** Note tile numbers that fit; skip off-topic, AI-slop and
   low-effort tiles. Say what you see in each pick (composition, palette, shapes,
   lighting, type), not just "looks nice".
4. **Go deeper on good hits.** `expand` a strong Behance/ArtStation result for the
   full project; `view` 2-6 favourites to study detail before you borrow from them.
5. **Board the keepers** when the user wants something to keep or share. Put the
   direction in `notes`: palette, what to take from each reference, what to avoid.
6. **Report back** with the sheet or board you used, ids and links, and a short
   synthesis: the shared visual language and how you'll apply it.

## Rules

- References are for learning direction, not copying. Don't trace or reproduce a
  specific artwork, character or logo; take ideas (shape language, palette,
  layout rhythm, lighting) and credit sources via `board.md` links.
- If a site fails or asks for login, keep going with the others and tell the user
  once; offer `login` only if that site matters for the task.
- An empty result usually means the query is too long or too specific. Shorten it.
- Contact sheets are thumbnails. Don't judge fine detail or text from them; `view` first.
