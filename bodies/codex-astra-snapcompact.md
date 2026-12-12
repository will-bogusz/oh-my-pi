## What

Snapcompact was reserving 5,024 tokens per image when Codex actually charges 2,882 for a full default page. Using the measured costs reframes the amount of conversation history that we can have.
 
At a 340k compaction trigger, the same replayed session kept 32 → 56 pages on Codex GPT-6.3 Astra, GPT-6.2 Astra and GPT-6.2 Sol. That's 460,992 more characters of history without shrinking the type.

## Why

Snapcompact draws older conversation history onto images. Until a model's image cost is verified, omp budgets conservatively and can discard history it has room to keep.

Unlike the earlier GPT rule in #15442, this one stays on Codex: no measurements on other hosts or sibling models. The planner uses the measured formula at all frame sizes on those three IDs, including overrides. No change to page layout, fresh reads, trigger or byte and image limits. If Codex changes its image pricing, remove the scoped rule to restore the fallback.

**Tradeoff:** context after compaction rose from 101,541 to 170,709 tokens, under the 204,000 target. Larger PNGs can hit the byte limit first.

## Testing

- On each model, sent the same prompt with zero, one, four and eight 1568×1562 snapcompact PNGs at `detail: original`. Subtracting the 32-token text control from total input gave 2,882, 11,528 and 23,056 tokens. Each image carried a six-digit readback code. All matched.
- At 1024, 1932 and 2048 px, plus a partial page and 2048 px at `auto`, `high` and `low`, measured input was within one token of the formula. The 1932 and 2048 `high` cases billed one extra token.
- Ran `AgentSession.compact` in memory on 1,208,968 characters from five synthetic `packages/snapcompact/research/toolflow.ts` transcripts with 4k recent tokens and a 340k trigger. Before: 594,312 kept. After: 1,055,304 kept. All 56 pages fit the image budget. GPT-6.1 Sol kept 56 in both runs.
- Asked each model (medium effort) 36 line, path, code and commit questions per synthetic `toolflow.ts` history with added git logs, one request per cap. On two ~1.2M-character histories (seeds 161 and 171), the archive contained answers to 30/72 questions at 32 pages and 65/72 at 56. This measures coverage and lookup, not reasoning quality.

| Correct answers ignoring whitespace | 32 pages | 56 pages |
| --- | ---: | ---: |
| GPT-6.3 Astra | 29/72 | 63/72 |
| GPT-6.2 Astra | 30/72 | 63/72 |
| GPT-6.2 Sol | 29/72 | 64/72 |
 
- `bun run gen:compat`; `bun test packages/catalog/test/ packages/snapcompact/test/snapcompact.test.ts packages/coding-agent/test/agent-session-snapcompact-{budget,frame-dead-end,trigger-room,reader}.test.ts`: 2,134 passed. The three measured model cases fail against the previous rules.
- `bun check` stops on existing formatting in `session-refs.ts`; the separate type check hits an existing `SessionMoveDetails` error in `session-move-notice.ts`. The changed test passes lint and formatting.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
