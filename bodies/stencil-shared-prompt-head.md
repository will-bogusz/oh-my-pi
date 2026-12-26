## What

I turned on OpenAI's cache markers for GPT-6.2 and later on the omp pass, because every new session and subagent there was paying to cache the same system prompt again.

Starting a second GPT-6.3 Astra session on the pass goes from $0.169 to $0.008 at list price.

| Second start, GPT-6.3 Astra on `stencil` | `main` | This PR |
| --- | ---: | ---: |
| New session, tokens read from cache | 0 of 16,892 | 16,823 of 16,892 |
| Parent plus two subagents, first requests | $0.439 | $0.030 |

omp already does this on OpenAI's own endpoint: it marks the end of the static system prompt and sends no `prompt_cache_key`. On `stencil` it sent a key per session, which keeps each session's cache apart.

## Why

The gate was "official OpenAI endpoint". The pass accepts the same markers, and later sessions read the prompt they mark. In my last eight days on the pass, all 22 first requests of GPT sessions read nothing from cache.

GPT-6.1 and earlier keep their key: on `stencil` omp sends their system prompt as `instructions`, which cannot carry a marker.

**One decision for you:** with no key, isolation between Cloud customers rests on Cloud rather than on omp's session ids. If Cloud shares one OpenAI organization across customers and you want them kept apart, Cloud can set a key per account and this still works.

**If it breaks:** an upstream that rejects the marker would answer 400. Removing the `class "openai"` block in `providers/stencil.kdl` restores the old request.

## Testing

Live on the pass with GPT-6.3 Astra, `main` against this branch: two fresh sessions in one folder, a session in another folder, a resumed session, and two batches of two subagents. Subagents that start at the same moment still both write, and the next batch reads. The opt-in `task.promptCacheFanout` setting, which makes the others wait for the first, now covers these models too; I did not turn it on here. A resumed turn reads its whole history as before.

I also checked the 12-hour head that `cacheRetention: "long"` asks for: accepted, and a new session read it.

`bun test packages/ai/test/openai-responses-cache-affinity.test.ts` checks the request for GPT-6.2 (marked, no key) and GPT-6.1 (key kept). The catalog suite passes with the regenerated rows.

`bun check` stops on TS7016 errors in files this branch does not touch; the same errors are on `main`.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
