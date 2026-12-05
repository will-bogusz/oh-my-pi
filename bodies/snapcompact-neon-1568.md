## What

I gave Gemini 4 Neon on Devin 1568 px snapcompact pages instead of 2048 px, because it reads the dense middle pages of a long archive far more exactly at that size.

#21623 did this for Carbon and Hydrogen; this adds Neon and its effort uids to the same rule, which matches Devin's `devin-agent` wire. Other wire APIs are unchanged, and a configured shape still wins.

## Why

On its regular pages Neon gains little, but an archive past its page budget is mostly dense middle pages (`8on16-bw`), and dense 2048 px is Neon's worst layout by far. 158 exact-answer questions over 3 real archives, asked through Devin at medium effort, 1 rep, omp 19.4.0's renderer (Menlo):

| Neon | chars/page | exact | identifiers |
|---|---|---|---|
| regular 2048 (`8on22-bw`) | 23,808 | .943 | .86 |
| regular 1568 | 13,916 | .975 | .94 |
| dense 2048 (`8on16-bw`) | 32,768 | .709 | .56 |
| dense 1568 | 19,208 | .987 | 1.00 |

- Dense 1568 − dense 2048: +.278 [+.209, +.348]. That pair changes page size and characters per page together. Regular 1568 − 2048: +.032 [−.013, +.076], unresolved.
- Dense 2048 − regular 2048: −.234 [−.310, −.158]; 30 of dense 2048's misses were "not found". The previous bitmap renderer gave a similar gap between dense 2048 and dense 1568 (−.301).
- Dense 1568 − regular 1568: +.013 [−.019, +.044]: no clear difference between dense and regular pages at 1568 px.

Dense pages for the readers measured on this renderer (Carbon's were not):

| reader | dense 2048 | dense 1568 |
|---|---|---|
| Hydrogen | .677 | .924 |
| Neon | .709 | .987 |

The price is history, as for Carbon and Hydrogen in #21623: a real compaction of a 1.32M-char coding history at default budgets keeps the whole archived span at 2048 px (41 pages plus text edges, 11.9 MB of base64 frames, where the 12 MB frame byte budget binds) and 1.13M at 1568 px (60 pages, 10.2 MB, where omp's 60-image cap for Devin's own endpoint binds).

Limits: one rep; Menlo only for Neon; measured through Devin only.

## Testing

- The compaction above, through `session.compact` with snapcompact, nothing sent: Neon on Devin 41 pages at 2048 px on `main`, 60 at 1568 px here (Carbon is 60 at 1568 px on both).
- `bun test packages/snapcompact/test` (170 pass): Neon and its effort uids on Devin resolve 1568 px beside Carbon and Hydrogen; Carbon and Neon on Google stay 2048 px. Fails with Neon removed from the rule.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)

