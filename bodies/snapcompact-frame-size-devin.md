## What

I gave Gemini 4 Carbon and Hydrogen on Devin 1568 px snapcompact pages instead of 2048 px, because they read the smaller pages back far more exactly.

One catalog axis beside 796d069236b's `snapcompact-variant`: `snapcompact-frame-size`, read through `resolveSnapcompactFrameSize` and applied over the model line's frame size in `idealShapeVariant`. One rule uses it: on `devin`, `gemini-4-carbon` and `gemini-4-hydrogen` get 1568; the grid stays `8on22-bw`. Precedence is unchanged: `snapcompact.shape` > the model's `snapcompactShape` > catalog > `MODEL_VARIANTS` and the family default. An out-of-range size is ignored, and frames never exceed `image-max-edge`. Neon, other hosts and `MODEL_VARIANTS` are untouched.

## Why

158 exact-answer questions over 3 real archives, asked through Devin at medium effort, 1 rep, on omp 19.4.0's installed-font renderer (Menlo):

| reader | 2048 px (23.8k chars/page) | 1568 px (13.9k) | difference [95% CI] | identifiers |
|---|---|---|---|---|
| Hydrogen | .842 | .968 | +.127 [+.070, +.184] | .69 → .94 |
| Carbon | .924 | 1.000 | +.076 [+.038, +.120] | .78 → 1.00 |
| Neon, not in the rule | .943 | .975 | +.032 [−.013, +.076] | .86 → .94 |

- Most pages of a long archive use the denser middle grid (`8on16-bw`). Hydrogen read those at .924 at 1568 px and .677 at 2048 px.
- omp's mean estimated cost per answered Carbon call: $0.62 on 1568 px pages against $1.04 on 2048 px (25k output tokens against 41k).
- Carbon now covers all three archives; these figures supersede the two-archive ones (.916, $0.60 / $1.28) in my earlier comment.
- The price is history. A real compaction of a 1.32M-char coding history for either model at default budgets: `main` keeps all of it on 41 pages at 2048 px (11.9 MB, where the 12 MB frame byte budget binds); this PR keeps 1.13M on 60 pages at 1568 px (10.2 MB, where omp's 60-image cap for Devin's own endpoint binds), dropping 192k chars (15%).
- Glyphs come from the installed font. Hydrogen in DejaVu Sans Mono, as an Ubuntu host picks it: .842 → .949, +.108 [+.044, +.171]. DejaVu and Menlo both derive from Bitstream Vera Sans Mono, so this covers those two defaults, not a different-looking face such as Consolas.
- Limits: one rep; Carbon in Menlo only, as Devin rate-limits it; measured through Devin only.

The axis and resolver are the same code as in #19880, which moves the rest of `MODEL_VARIANTS` into the catalog.

## Testing

- The compaction above, through `session.compact` with snapcompact on `main` and here, nothing sent: Carbon and Hydrogen on Devin 41 pages at 2048 px → 60 at 1568 px; Neon 41 at 2048 px on both.
- `bun test packages/snapcompact/test` (168 pass): Carbon and Hydrogen on Devin resolve 1568 px, Neon on Devin and Carbon on Google stay 2048 px, a configured `snapcompactShape` still wins. Fails with the rule removed.
- `bun test packages/catalog/test` plus `precheck --affected-tests` files (2,017 pass); coding-agent snapcompact suites (115 pass).
- snapcompact typecheck, oxlint and oxfmt on the changed TypeScript pass; catalog typecheck fails only on `main`'s own `session-move-notice.ts` error.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)


