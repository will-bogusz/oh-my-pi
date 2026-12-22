## What

I started using opus 5.6 in it and it has a huge context window and im wondering why it didnt appropriately auto compact

"It" was a session in an omp 19.8.6 process, started before 19.8.7 added Opus 5.6. The model could be picked, but it had no context window, so auto-compaction never ran, despite a configured limit for `anthropic/*`. Anthropic's model list reports the missing values and omp now reads them:

| An Opus model newer than the running omp | `main` | this PR |
|---|---|---|
| Context window and output limit in `omp models` | `-` / `-` | `1M` / `128K` |
| Accepts images | no | yes |
| Auto-compaction | never runs | runs at the usual point |

Limits omp already has still win: bundled rows first, then models.dev. A row that lacks image input gets it when Anthropic's list says the model reads images.

## Why

omp offers whatever `/v1/models` returns, so a new Claude model appears in the picker before a release, or models.dev, describes it. The code assumed that endpoint carries no token limits. It now returns [`max_input_tokens`, `max_tokens` and `capabilities`](https://platform.claude.com/docs/en/api/models/list) for each model, and omp dropped them. With no window, `shouldCompact` returns false, and the session grows until the provider refuses the request.

- **Read from the endpoint, not another KDL rule.** The rules already supply limits for some Claude lines, but they need a release for each new one.
- **Not covered:** pricing, which the endpoint does not report, and models from other providers that report no window.

If Anthropic renames these fields, a new model goes back to showing `-` in `omp models`; bundled models are unaffected.

## Testing

- **The CLI, end to end, on `main` and on this branch.** A local proxy listed Opus 5.6 under an id no catalog knows (Haiku 5.5 answered the turns), with the compaction limit set to 60K. On `main` the session reached 204K tokens over three turns and never compacted. On this branch it compacted before the second and third turns (from about 105K to under 6K each time).
- **Anthropic's live `/v1/models`:** all 18 rows returned both limits.
- **Regression test:** `bun test packages/catalog/test/anthropic-discovery.test.ts` covers an unknown model, one models.dev lists only partly, a text-only one, and a bundled one whose limits must not change. It fails with the source change reverted.

Review first: the `mapModel` callback in `anthropicModelManagerOptions`.

---

- [x] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
