## What

We found the default image attachment limit was artificially clipping how many could be sent to the omp pass/stencil provider, meaning snapcompact could not be used to full abilities. We tested the limits and updated to reflect accurately

SnapCompact can now keep up to 80 archive pages instead of five on the omp pass models below, when the context and request size allow it. Screenshots and archive pages share these per-request budgets.

| Stencil Cloud model | Images | Inline image data |
| --- | ---: | ---: |
| GPT-6.3 Astra | 200 | 48 MB |
| Claude Opus 5.5 and Haiku 5.5 | 600 | 48 MB |
| Gemini 4 Neon | 80 | 48 MB |
| DeepSeek V4.1 Flash | 600 | 20 MB |

## Why

OMP used the five-image fallback for unknown hosts, so it could discard the middle of a conversation before sending anything to Stencil Cloud. Replaying 12 sessions offline with Astra's archive settings and just this change kept 124 of 142 supporting passages, up from 51.

These are working budgets, not provider maxima. Cloud rejected requests above 64 MiB on all three API protocols. SnapCompact gets half the inline image budget, leaving room for screenshots. Larger archives can use more input tokens. Custom gateways and untested models keep their existing limits.

## Testing

Sent marked images through omp pass. Astra accepted 1,000 small images and read all 16 keys from real archive pages through the delta tunnel. Both Claude models accepted 600 images and rejected 601. Neon accepted 80 in a 32 MB request.

DeepSeek accepted 601 but miscounted them, so the budget follows its [documented limit](https://api-docs.deepseek.com/guides/vision#limits). A 20 MB image worked. A 60 MB image timed out after 240 seconds.

`bun test packages/snapcompact/test/snapcompact.test.ts -t 'lets an omp pass'` fails on main (five pages) and passes here (80). The same test checks the byte allowance and the fallback for a proxy.

`bun run gen:compat` reproduced the catalog byte for byte. 245 focused tests passed, plus 43 delta tunnel tests on Bun 1.4.5. TypeScript lint and formatting passed. Full `bun check` not run.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
