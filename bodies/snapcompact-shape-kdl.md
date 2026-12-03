## What

I moved the rest of snapcompact's frame shapes into the catalog, next to the `snapcompact-variant` rule 796d069236b added for Opus 5.5 and Terra, so the regex table is gone and no bundled catalog model changes shape.

796d069236b put the grid in KDL for two models and left the rest on `MODEL_VARIANTS` (a regex over the model id) and a TypeScript check for high-res Claude. Those rows now use the same axis, plus the frame size the axis doc leaves to "the reader's resolution tier":

| Rule | Sets | Unassigned |
|---|---|---|
| `snapcompact-variant` | the grid | the wire family's grid, as on `main` |
| `snapcompact-frame-size` (new) | the edge for a tier that reads larger frames at no extra cost: Opus 4.7+/Fable/Mythos 1932, Gemini 2048 | the grid's own |

The frame-size axis also ships alone in #21623.

Precedence is `main`'s: `snapcompact.shape` setting > the model's `snapcompactShape` (#19591) > these rules > the wire family's grid. The Opus 5.5 and Terra pins resolve as before.

**Beyond the move:** a model whose id names no lineage gets the frames of the lineage the catalog classifies it as, as Claude already does on `main`. A custom `house-vision-model` classified as Gemini 3.5 gets 2048 px; on `main`, 1568. Keeping `main` here means keeping an id match.

## Why

`AGENTS.md` keeps model-conditional policy out of TypeScript, and this was snapcompact's last regex table; it also cannot scope anything to a host.

- The size is its own scalar axis so a host rule can set only the size and keep the lineage's grid. On the old bitmap-font renderer, Gemini 4 models on Devin read 1568 px frames more exactly than 2048 px; that predates installed fonts, and any host rule is its own PR.
- Where the regex and the lineage disagree today (unclassified Kimi/GLM rows, o-series behind Anthropic-compatible gateways, Abliteration's GLM rows, DeepClaude), `// residue:` rules keep the regex's result.

## Testing

- `resolveShape()` on `main` and here for 7,475 distinct models: every bundled catalog model plus the cached rows on this machine that differ from them. All 7,475 match in grid, size, token estimate and detail hint with a configured `snapcompactShape`, and 7,427 without. The 48 others are Devin Fusion pairings in old cache snapshots, written before `main` stopped discovering them (0ba99d7b351).
- `bun test packages/snapcompact/test` (168 pass); the `house-vision-model` row fails on `main` (1568, expected 2048).
- `bun test packages/catalog/test` with the `precheck --affected-tests` files (2,017 pass) and the coding-agent snapcompact and compaction suites (419) pass.

---

- [x] Catalog and snapcompact typecheck, oxlint and oxfmt pass
- [x] Tested locally
- [x] CHANGELOG updated

