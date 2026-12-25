## What

I made omp use what Kilo and NanoGPT already say about a new model, so its limits and image support don't have to wait for an omp release.

With a Claude id that omp does not know, listed by both gateways:

| | `main` | This PR |
|---|---|---|
| On Kilo, in `omp models` | context `-`, output `-`, no images | `1M`, `128K`, images |
| On Kilo, at 990K of 1M tokens | next turn is sent as is | compacts first |
| On NanoGPT, with an image attached | image is not sent to it | image is sent |

**Nothing omp already knows is replaced.** A Kilo model with a bundled context window keeps its bundled limits, request budget and image setting. A bundled NanoGPT model keeps its image setting.

**Beyond brand-new models:** 32 Kilo models that omp ships without any limits (Perplexity Sonar, for example) are filled the same way, and 15 of them gain image input. omp now sends the output limit Kilo lists for 30 of them, up to 64,000, where it sent none.

## Why

A gateway lists a new model before omp ships a row for it. With no window, omp cannot compact before the session is full, so it grows until the host refuses a request. #23844 fixed the same gap for Anthropic's own list.

- **NanoGPT's `vision: false` removes nothing.** The flag only adds images to a model omp does not bundle.
- **A new model that is already in Stencil's catalog** takes Kilo's limits over Stencil's, except that a listed output limit of exactly 4,096 still loses to a larger one there, as on `main`.
- **Not covered:** facts omp ships that differ from the list, such as Claude Sonnet 5.6 on NanoGPT, which omp has as text-only.

If a gateway renames these fields, new models go back to showing `-` or no images.

Supersedes #24394.

## Testing

- **Real discovery on `main` and on this branch**, with both gateways' public lists from today plus the unknown Claude. On Kilo 33 rows changed: that one and the 32 without limits. On NanoGPT only the unknown Claude changed. The other 2,140 rows are identical.
- **Real turns** through the CLI, with both chat endpoints faked: the requests omp sent for an attached image, and for a second turn after the host reported 990K prompt tokens.
- **Regression tests:** `bun test packages/catalog/test/kilo-discovery.test.ts packages/catalog/test/nanogpt-model-limits.test.ts`. One test in each file fails with the source change reverted. The Kilo one resolves through the model manager, with a new model that lists 4,096 and a bundled one listed at twice its limits.
- **Not run:** a paid turn on either gateway.

Review first: the `mapModel` callbacks in `kiloModelManagerOptions` and `nanoGptModelManagerOptions`.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
