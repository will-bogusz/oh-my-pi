## What

I made omp use what Kilo and NanoGPT already say about a new model, so its limits and image support don't have to wait for an omp release.

A model newer than the running omp now gets its context window, output limit and image support from Kilo's own model list, and its image support from NanoGPT's.

Both lists report these facts. omp took only the price from Kilo's, and skipped the image flag in NanoGPT's:

| | `main` | This PR |
|---|---|---|
| A new Claude on Kilo, in `omp models` | context `-`, output `-`, no images | `1M`, `128K`, images |
| The same model at 990K of 1M tokens | next turn is sent as is | compacts first |
| A new Claude on NanoGPT | no images | images |
| Claude Sonnet 5.6 on NanoGPT today | an attached image is not sent to it | image is sent |
| Tencent Hy4 Flash on Kilo today | shown as 1,024,000; Kilo lists 262,144 | 262,144 |

**Also changes for models omp already knows:** Kilo's reported limits now replace the bundled ones, as NanoGPT's already do. In today's list that changes 10 known windows and 87 known output limits. omp sends the output limit with each Kilo request, capped at 64,000, so 18 of those models now ask for more output (Llama 3.1 8B goes from 4,096 to 64,000). Limits set in the KDL rules still win (Haiku 5.5, the GPT-5 Codex models).

## Why

A gateway lists a new model before omp ships a row for it. With no window, auto-compaction never runs and the session grows until the host refuses it. #23844 fixed the same gap for Anthropic's own list.

- **Read the list, not another rule.** The two image rules for Claude 5.6 on Kilo existed only because discovery ignored the field, so they are removed. A regenerated Kilo catalog keeps every image flag without them.
- **NanoGPT can add image support, never remove it.** Its list says no images for a few models that omp has as image-capable (Nova, Ministral, o1). Those stay as they are.
- If either gateway renames a field, new models go back to showing `-` or no images; bundled models keep their bundled values.

## Testing

- **Real discovery on `main` and on this branch**, with both gateways' public lists from today plus one Claude id omp does not know. Of 476 Kilo rows matched, those with no window went from 32 to 0, no output limit from 33 to 0, and missing images from 25 to 0. NanoGPT rows missing images went from 9 to 0 of 583.
- **Real turns** through the CLI, with the two chat endpoints faked: checked the requests omp sent for an attached image, and for a second turn after the host reported 990K prompt tokens.
- **Regression tests:** `bun test packages/catalog/test/kilo-discovery.test.ts packages/catalog/test/nanogpt-model-limits.test.ts`. One test in each file fails with the source change reverted.
- **Not run:** a paid turn on either gateway.

Review first: the `mapModel` callbacks in `kiloModelManagerOptions` and `nanoGptModelManagerOptions`.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
