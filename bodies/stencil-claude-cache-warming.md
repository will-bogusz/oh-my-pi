## What

I turned on omp's idle cache warming for Claude on the omp pass, because its cache expired after five idle minutes there while direct Anthropic sessions were kept warm.

Continuing a 144K-token Claude Opus 5.6 session after seven idle minutes now costs $0.03 plus one $0.03 refresh, instead of about $0.72 to cache it again (list prices).

`providers.cacheWarming` is on by default and already does this for direct Anthropic: shortly before the entry expires it sends a `max_tokens: 0` request, which reads the prompt, bills no output and restarts the lifetime. The pass had no refresh declared, so omp let the entry go.

The same setting also refreshes the cache during long tool calls and can bridge very long ones with a compaction, and both now apply to Claude on the pass. The existing limits apply unchanged. omp refreshes only while the expected saving is worth it, so small prompts are still left to expire, and it stops after 30 idle minutes.

## Why

The refresh is declared per endpoint because a gateway may not take it. The pass does: it answered the zero-token request with a full cache read, and the next turn read the same entry.

Related: #23937, which changes how late a refresh may fire.

The rule covers Claude on the Messages API only. The OpenAI-style APIs have no such request, so a refresh there would be a full, paid generation; a test keeps that boundary.

**If it breaks:** if the pass routes to a host that refuses the request with a 400, the warmer already stops refreshing that model for the session; any other error ends that idle period's refreshes. Removing the `on "stencil"` block in `classes/anthropic.kdl` restores `main`.

**Not changed:** entries keep Claude's 5-minute lifetime. The pass also accepts the 1-hour one, but its writes cost more on every turn.

## Testing

Live on the pass with Claude Opus 5.6:

- Four short conversations continued after 7.5 idle minutes. The two refreshed at 4 minutes read their whole prompt; the two left alone read nothing.
- An omp session left open and idle for seven minutes. At 144K tokens it sent one refresh and the next turn read the whole prompt. At 27K and 96K tokens it sent none and the prompt was cached again, which is the existing cost check. `main` never refreshes; the $0.72 above is 144K tokens at the cache-write price.

The catalog and cache warmer suites pass with the regenerated Stencil rows.

`bun check` stops on TS7016 errors in files this branch does not touch; the same errors are on `main`.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
