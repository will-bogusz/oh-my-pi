## What

While a password field had focus, my agents got the same 430-character secure-input note on every `computer` call, about 17 times in a row during one checkout, so now it comes once when secure input turns on and again only when something about it changes.

| A `computer` run that ends with... | `main` | This PR |
|---|---|---|
| secure input on, first run | the note | the note |
| secure input on, same holder, later runs | the note again, every run | nothing |
| a new holder, or the first run in another session, after a compaction or after a branch switch | the note | the note |
| secure input off, after a run that got the note (or the first run after a branch switch) | nothing | one line: it is off, and `capabilities()` says whether Escape stops takeover input |
| the screen locked | the lock note only | the lock note only (the secure-input record is left as it was) |

The note gains one line saying it is not repeated and that a later note says when it ends, so silence between the two means it still holds. The record lives with the session's computer prelude and only decides which runs carry the note: `capabilities()`, input delivery and `globalEscape` are untouched, and a session that never meets secure input does no extra work.

## Why

Secure input holds for as long as a login step takes, and every run in it repeated the full note. In a month of my sessions one checkout carried it on about 17 consecutive results. The model needs it when it might start relying on an Escape stop the user cannot give, and `capabilities()` still reports `secureInput` on any later call.

This reverses one line of #18982's body, which shipped the note with every call "like the lock note"; the review threads there did not discuss it, but it is the decision to look at here. The lock and sleep notes still come with every run and are not part of this change.

Rejected: a short reminder on every later run. It still costs a line per call and says nothing `capabilities()` does not.

## Testing

The real prelude, worker and macOS natives on macOS 26 (`computer` runs that only read `capabilities()`), with a hidden-answer `display dialog` holding secure input for 6 runs and then closed:

| | `main` | This PR |
|---|---|---|
| Bytes of notes over the 6 runs with secure input on | 2,556 (426 per run) | 508 (first run only) |
| First run after it ended | nothing | the 143-byte "off" line |

On the fake native session in `test/tools/computer.test.ts`, 17 runs with one holder carry 7,140 bytes of notes on `main` and 502 here (50 runs: 21,000 against 502).

`scopes a display-sleep notice to the session's display, and notes secure input once per change unless locked` now also checks the second run with the same holder (no note), a run after a compaction (the note again), the first run after secure input ends (the off line) and a run after switching back to an earlier branch (the off line again). With the change to `computer.ts` reverted it fails on the second run; the file passes 156 of 156 on the branch.

```sh
bun test packages/coding-agent/test/tools/computer.test.ts -t "secure input"
```

Not run: a model eval of agents given the note once against every call. The note a model reads when secure input turns on is `main`'s plus one line, and the off line is new.

---

- [ ] `bun check` passes (111 type errors in untouched files, the same list as `origin/main` on the same host)
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
