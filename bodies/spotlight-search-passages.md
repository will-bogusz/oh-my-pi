## What

regarding smarter evidence selection, isn't this what spotlight is supposed to do? why isn't it used here? can we evaluate how well it works for something like this so we can consider getting it for first class support here?

It is, but `web_search` cut every snippet to 240 characters before Spotlight saw it. On 42 captured search responses, each case's target fact (a literal marker such as `10 credits`) reaches the model in 6 of 42 before and 27 of 42 after; the returned snippets held it in 30. No case that matched before stops matching.

An agent's own `web_search` call now splits each snippet over 240 characters into passages, ranks all of them in one Spotlight request against the call's intent (its query when it has none), and shows each source's two best passages in snippet order, within 480 characters, `…` marking skipped text. Order, URLs, short snippets, notes, the answer, citations and `details.response` stay as they are. Only sessions with `spotlight.experiment.enabled` (off by default) change, and only for calls the agent made, not eval's tool bridge or tool commands.

Holdout shows the heads and journals the would-be passages; score-free or a failed ranking picks passages by query words locally. A ranked call writes one `spotlight:shape` entry (`steps: ["passages"]`) and is claimed, so the wrapper never ranks it twice; a ranking failure never retries the search; snippets are secret-redacted whole before splitting.

## Why

Parallel and Exa return excerpts of several KB, and the head is often a table header or page chrome. Spotlight shaped `web_search` output only after `formatForLLM` had cut it.

| | heads (today) | query words | Spotlight | whole snippets |
|---|---|---|---|---|
| target marker in model text | 6/42 | 19/42 | 27/42 | 30/42 |
| median result size | 1,515 chars | 2,302 | 2,146 | 19,897 |

The one decision: whether an experiment session's search result should take about 40% more characters to carry its evidence.

## Testing

- `bun test test/web/search/spotlight-passages.test.ts` runs the wrapped tool as an agent call: passages with one Spotlight request and no secret sent, even one cut across a passage boundary; failed ranking falls back with one search; a call cancelled mid-ranking rejects; holdout shows heads; experiment off and a non-agent call show heads and send nothing. `test/web/search` and `test/spotlight/wire.test.ts` pass.
- Live through Parallel, query `site:help.openai.com ChatGPT Codex credit rate card GPT-6.3 Astra cached input tokens per million output`: off, the cached-input rate `10 credits` is missing; ranked, it shows after one Spotlight request of about 200 ms; score-free and an unreachable Spotlight show it via the fallback; held out, heads show and the entry says `holdout: true`.
- The table replays 42 public Parallel responses (21 questions, two phrasings) through `rankSnippets`, counting literal marker matches, not answer quality. Spotlight: median 173 ms per call.
- `bun check` is unticked because I ran coding-agent's `bun run check` (lint, format, types), which passes, not the root one, which also checks Rust this diff does not touch.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
