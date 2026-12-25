## What

I'd like to explore the idea of snapcompact fallback when switching models, and generally exploring more cross model/provider switching behaviors. I have a feeling this is underexplored right now, and probably not optimized.

Here a text-only retry fallback was skipped as too big for its window, because the fit check charged it for the image frames the failed model had read, which it is never sent.

> **Context.** Snapcompact keeps old history as images. A model without image input gets that history as text instead. Before a retry falls back, `contextFitsModel` asks whether the candidate's window holds the request.

GLM-5.3 Flash (reads images) on an 80-frame archive, last request billed 250,000 tokens, two text-only fallbacks with 203K windows, both the primary and the first fallback returning 503:

| | `main` | This PR |
|---|---|---|
| Tokens charged to GLM-5 (172,340 usable) | 250,003 | 115,736 |
| Models tried, in order | GLM-5.3 Flash, retried | GLM-5.3 Flash → GLM-5 → GLM-5.1 |

## Why

The check takes the larger of two numbers: the last reply's billed usage, and a local count of the candidate's own request. Only the second followed the switch from frames to text.

The billed number now moves by the difference: the archive's text at the candidate's count, minus the form that was billed. The replayed-reasoning shift beside it works the same way.

- The billed form is read from the reply the usage rests on, now exposed as `ContextUsageBreakdown.anchor`. After a first fallback fails without replying, that reply is still the original model's; using the active model would skip the second fallback above.
- Where an archive's text costs more than its frames, the charge goes up, so a candidate that would have overflowed is now skipped.
- Unchanged: candidates that read frames, sessions without an archive, and text readers that get the text that was billed.
- Rejected: dropping the billed number for these candidates. It is the only one that covers everything else in the request exactly, and without it a fallback billed 230,000 tokens of mostly ordinary conversation was let onto a 203K model.

**Review first:** `#archiveTextShift` in `session-maintenance.ts`.

## Testing

- `agent-session-snapcompact-reader.test.ts` runs both hops through a real `AgentSession` with a mock provider, on a smaller archive. On `main` neither fallback is tried; with the active model as the billed reader, the second is not.
- The table's session, plus GLM-5 billed 195,000 tokens as text with GLM-5.1 as its fallback: still skipped, as on `main`. The bills are set by the test provider; frame prices are omp's own estimates.
- The snapcompact, compaction, retry-fallback, stats and context-fit test files: 961 pass, 1 fail (`smolscan-compaction.test.ts`, failing on `main` too).
- `bun run check:ts` passes; no Rust changed.

```sh
cd packages/coding-agent && bun test test/agent-session-snapcompact-reader.test.ts test/context-fits-model.test.ts
```

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
