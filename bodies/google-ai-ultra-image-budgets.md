## What

I measured the new `google-ai-ultra` provider's image limits and billing and added them to its catalog rules so sessions and snapcompact archives stop hitting the unmeasured 5-image and 3 MB defaults.

For all four bundled `google-ai-ultra` models (`gemini-4-hydrogen`, `gemini-4-neon`, `gemini-4-carbon`, `gemini-3.5-flash-lite`) on the official Interactions endpoint:

| Budget | Before | After |
| --- | --- | --- |
| Request images | 5 | 200 |
| Archive frames | 5 | 80 |
| Archive inline bytes | 3 MB | 60 MB (half of 120 MB inline) |
| Planned frame cost | 5,024 tokens | 1,089 tokens |

All four rules live under `on-api "google-interactions"` inside `provider "google-ai-ultra"`. Custom proxy `baseUrl` overrides and alternate wire APIs (`google-generative-ai`) keep the 5-image / 3 MB floor (`catalog-endpoint-budgets #true` via `reachesBudgetedHost`); a same-wire custom proxy retains the 1,089-token rate per the catalog's model-and-wire billing policy without inheriting the official payload limits. Unmeasured models and non-Interactions wires inherit the Gemini 3+ unverified 1,120-token fallback.

## Why

`google-ai-ultra.kdl` shipped with no image-count, inline-byte, or verified `image-tokenization` rules, so any session carrying more than 5 images evicted screenshots and compacted archives down to 5 frames while over-estimating frame cost by 4.6x.

Live probes against `generativelanguage.googleapis.com/v1beta/interactions` confirmed:
- Modality-breakdown probes (`input_tokens_by_modality`) reported exactly 1,089 image tokens per image from 1024 px through 2048 px on all four models, 87,120 image tokens on 80 dense 2048 px frames across all three Gemini 4 models, and 217,800 image tokens on 200 frames on `gemini-4-neon`.
- Boundary acceptance probes through `streamGoogleInteractions` sent 200 inline PNGs totaling 131.76 MB base64 in one request and succeeded on all four models (total input tokens 217,806 to 218,577); `gemini-3.5-flash-lite` accepted 500 dense 2048 px frames (133.61 MB, 544,500 image tokens).

200 images matches `google.kdl` and `google-vertex.kdl`, and 120 MB inline stays below the 131.76 MB measured floor while leaving 60 MB for archive frames and 60 MB for live screenshots.

## Testing

- `bun run gen:compat` — cleanly regenerated `packages/catalog/src/compat/rules.json`.
- `bun test packages/catalog/test/image-tokenization.test.ts packages/snapcompact/test/ packages/coding-agent/test/session/provider-image-budget.test.ts` — 326/326 passed, covering all four bundled models on `google-interactions`, unverified fallback on `google-generative-ai` and unmeasured models, official endpoint 200-image / 120 MB clamping, and custom-proxy / alternate-wire fallback to 5 images and unbudgeted bytes.
- `bun check` — passed.
- Live `streamGoogleInteractions` boundary probe: 200 inline PNGs (131.76 MB base64) succeeded on all four bundled models.

---

- [x] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
