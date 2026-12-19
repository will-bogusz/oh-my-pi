## What

and regarding full excerpt retrievability, is there precedent/pattern that exists elsewhere in omp already ? I feel like this offloading to artifacts allowing later retrieval is already a strong pattern?

`web_search` cuts each source excerpt to 240 characters, and until now the rest of what the provider returned sat in `details`, which the agent never sees. When a search cuts any excerpt, the full excerpts are now saved once as a session spill and the result ends with a `local://` range per cut source. URL reads and the `github` tool already point at their full output this way:

```
Full text of the shortened excerpts, readable without fetching the pages:
[1] local://0.log:2-56:raw
[3] local://0.log:77-120:raw
```

A `read` of a range returns the provider's excerpt (secrets redacted, within the read tool's output budget) without a new fetch. Provider routing, filtering, the formatted list, citations and `details` stay as they are.

**Decisions**

- A source gets a range only when its snippet is over the 240-char cap, so a search with only short excerpts writes nothing.
- Ranges are `:raw` and leave the title/URL line outside, so a long single-line excerpt comes back as one unclipped line.
- Session secrets are redacted before the save, and the ranges are counted after redaction.
- A failed save or released session returns the result as it was, with no error and no further provider attempt.
- I didn't point at the full page, since that needs a new fetch and pulls in far more than the search returned.

Non-goals: full web pages; `omp q`, which has no session; and `webSearchCustomTool`, whose context has no secret-redaction boundary, so it returns `executeSearch()`'s result as before.

## Why

The cut often lands before the answer. On a live Parallel search for the Codex rate card on help.openai.com, the GPT-6.3 Astra row (`200 credits | 10 credits | 1,000 credits`) sits past character 240 of the top excerpt, so the agent's result never shows the cached input rate. Getting the rest in a normal tool turn means opening the page again, even though omp already has the text.

## Testing

- `bun test packages/coding-agent/test/web/search/full-excerpts.test.ts` drives `WebSearchTool.execute` and then `ReadTool` on each emitted range. It covers long single-line, multi-line, exactly-240-char and off-scope sources (the last never saved), nothing saved when nothing was cut, a failed save leaving the result unchanged after one provider call, and redacted secrets with ranges still exact. Three of the four fail with the change reverted.
- The affected suites pass (84 tests across 7 files, this one included).
- Live, one Parallel search: all 5 excerpts were cut, each range read back the provider's full excerpt, and 2 of them contain the rate the preview hides. On the branch, one of two Haiku 5.5 turns answered "10 credits" by reading `local://0.log:2-72` instead of fetching the page. On `main`, the same prompt fetched the page.

---

- [ ] `bun check` passes (not run; oxlint, oxfmt and tsgo on the touched files are clean)
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
