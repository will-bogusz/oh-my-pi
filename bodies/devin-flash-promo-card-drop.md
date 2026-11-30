## What

SWE-2 Flash's enterprise promo on Devin ended on Nov 18, so I dropped the dated card and seeded the list price omp has been estimating with since.

The price omp shows and estimates for `swe-2-flash` and its raw effort uids is the same before and after: Devin's published Enterprise list price, $0.10 input / $0.50 output / $0.01 cache read / $0.125 cache write per 1M tokens. Its `cost-fallback` in `providers/devin.kdl` was the promo rate (25% off) plus a `list-price` card from 2026-11-18 18:00 UTC; it is now the list price alone. The one visible difference: a freshly discovered row no longer carries the expired schedule, so `omp models --json` drops its `timeBased` field.

> **Devin context.** `cost-fallback` seeds OMP's estimate only for rows Devin's catalog reports without a token price. A dated `effective-rates` card switches that estimate at its `effective-from`, so after that instant the card is the price and the earlier rate only prices older timestamps.

## Why

The promo half has been dead since 2026-11-18 18:00 UTC: every request estimated after it gets the card ([Devin's models page](https://docs.devin.ai/desktop/models): "Afterward, all three variants cost $0.10 … $0.50"). Keeping it leaves a promo rate in the file that reads as current to the next person editing it. Old requests are not repriced: `omp stats` reprices from bundled rows, and SWE-2 Flash is discovered, not bundled.

Not changed: the list price, the id list, and the other dated Devin cards. Gemini 4 Carbon's card is past its date too but stays, since Devin still reports the promo price after it, so the card still sets what omp shows. A row built before this change and rebuilt from itself keeps its old schedule, which resolves to the same list price today.

Maintenance: none new. If Devin changes SWE-2 Flash's list price, the four legs in this block are the one place to edit.

## Testing

- `bun packages/coding-agent/src/cli.ts models devin --json` from the parent commit and from this branch, same account: the only difference is the `swe-2-flash` row losing `timeBased`; its `input`/`output`/`cacheRead`/`cacheWrite` are 0.1/0.5/0.01/0.125 on both.
- `devin-discovery.test.ts`'s promo-cutoff case now checks that `swe-2-flash` and the raw `swe-2-flash-max` build at list price with no `timeBased` schedule. With the KDL and `rules.json` change reverted it fails; with it, `bun test` in `packages/catalog` passes.
- `bun run gen:compat` regenerated `rules.json`; `models.json` is untouched since no bundled row changes.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
