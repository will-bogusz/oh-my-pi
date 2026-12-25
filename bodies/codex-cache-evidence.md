## What

I was digging into the supposed permanent caching that codex supports, and found bug with how we were tracking/reporting state of cache for a given request.

The Codex cache marker, hover and `/session` now show what the last reply read from cache. A zero counts as a miss even after an earlier hit. Missing usage doesn't count as a miss.

<img width="540" alt="After an earlier hit, Codex reported zero cached tokens. The old panel predicted another hit; the new one shows the miss." src="https://github.com/user-attachments/assets/e3e54820-8083-4b2a-bf61-9e2e7b75e9a3" />

## Why

A reply that read and wrote zero tokens didn't replace the previous cache entry. That let the UI keep showing an earlier hit, even from a different model. The display now reads the latest reply separately from the entry used for idle compaction.

Codex usage and the generated RPC clients carry an optional `cacheReadMissing` flag when a prompt count arrives without a cache counter. Older transcripts don't distinguish that from a reported zero. Requests, token accounting and timed expiry are unchanged.

## Testing

- Resumed a signed-in Codex session after six hours. The earlier reply read 7,743 cached tokens, then the provider reported zero. Opened that transcript at the miss in Tern on 19.7.0 and this branch (above). Also checked a hit and a first reply with zero cached tokens.
- Checked the marker and hover, including missing usage, with `omp gallery --tool prompt_cache --plain` and the composer tests.
- After rebasing, `bun run check:ts` and 214 focused tests passed; full `bun check` was not rerun., including a model switch, a failed reply with usage and an omitted counter. Repro: `bun test packages/ai/test/openai-codex-stream.test.ts packages/coding-agent/test/{session/prompt-cache-status,ui/status/composer-facts}.test.ts`.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)


