## What

On long sessions omp froze for seconds after auto-compactions because it rewrote the whole session file just to fix one token count, so I made the count right before the compaction is written.

In a session that has used `eval`, a compaction writes its entry and then the eval state note right after it, but the entry's `tokensAfter` (the after-count on the transcript divider) was worked out without that note. The auto-compaction tail then projected again, found the difference, and called `rewriteEntries()` to change that one number, which writes a full copy of the session file. Now `#commitCompactionEntry` builds the note first and counts it, so that correction never happens and the compaction only appends.

| After an auto-compaction in a session that used `eval` | `main` | This PR |
|---|---|---|
| Session file | written again in full to correct `tokensAfter` | appended to |
| Divider after-count | right once the rewrite lands | right from the first write, live and after resume |
| Divider after-count on `/compact` | short by the eval note (164 against a 291-token context in the test session) | counts it |

The post-commit check in `#commitAutoCompactionResult` stays for what it was added for, an elide or image-drop rescue that shrinks the context after the commit, and those still rewrite the file, as do dead-end warnings. It now counts the committed branch as built instead of projecting a second compaction on top of it, which cut the note off when a compaction kept no tail (as native compaction can) and would have put the low count back.

## Why

omp's own `ui.loop-blocked` watchdog on a Windows 10 machine logged 96 `session.rewrite` stalls within ten minutes of a compaction over 112 hours on a 1.43 GB session that used `eval`, a median 7.7 s each. On a Mac this correction cost about 1 s on a 453 MB session, timed to the second against a snapcompact commit with an eval state note right behind it. Each one copies the whole file.

Related: #20918 turns `rewriteEntries()` callers, this one included, into appended `entry_patch` records. This PR is the narrow fix for the rewrite that follows each compaction: here no rewrite is needed at all.

## Testing

| Two `omp -p` turns on `claude-haiku-5-5`, `eval` only, `compaction.thresholdTokens: 40000`, turn 2 auto-compacting | `main` | This PR |
|---|---|---|
| Session file inode across turn 2 | replaced (full rewrite) | unchanged (appended) |

`test/agent-session-eval-compaction-fork.test.ts` gains "counts the eval snapshot in an auto-compaction's tokensAfter without rewriting the session file", with a row where the summary keeps a tail and one where it keeps none. A session that ran `eval` crosses its 40% trigger; the test asserts no `rewriteEntries()` call, a `tokensAfter` equal to the local estimate of the next request (system prompt, tools and messages, eval note included), and the same value after reopening the file. On `main` the first row rewrites; with only the earlier count fixed, the keep-nothing row rewrites; with the correction simply deleted, the count comes up short.

```sh
bun test packages/coding-agent/test/agent-session-eval-compaction-fork.test.ts
```

Not run: the Windows machine itself; the stall there is the same `rewriteEntries()` call, and its cost scales with file size and disk.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
