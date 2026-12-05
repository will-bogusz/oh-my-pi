## What

I added a case to the test that switches a session to DeepSeek V4.1 Flash: the archive now also comes from Claude Opus 5.5, so DeepSeek must get the archive's text even when a re-render would apply.

## Why

#19620 re-renders a snapcompact archive in the shape of the model reading it; #21647 gives DeepSeek V4.1 Flash the archive's text instead of frames. They meet in `#readerSummary` in `session-maintenance.ts`. The existing DeepSeek test starts from a GPT archive at 1568 px, already in the shape DeepSeek would get, so it can't tell which of the two paths ran first. A Claude Opus 5.5 archive is drawn at 1932 px, so it would be redrawn if shape selection ran before the text view.

Test only; no code or CHANGELOG change.

## Testing

- `bun test packages/coding-agent/test/agent-session-snapcompact-reader.test.ts`: 24 pass.
- With the re-render tried before the text view in `#readerSummary`, the Claude row fails (DeepSeek gets 6 images instead of 1); the GPT row and the old test pass.
- With the text-view branch reverted (`reader.withoutFrames && !reader.readsImages`), both rows fail.

---

- [ ] `bun check` passes (not run: test-only change; the reader file's tests, oxlint and oxfmt pass)
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
