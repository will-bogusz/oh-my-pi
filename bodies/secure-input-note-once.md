## What

While a password field had focus, my agents got the same 430-character secure-input note on every `computer` call, about 17 times in a row during one checkout, so now the full note comes when secure input turns on or changes holder and the runs in between carry one line.

| A `computer` run that ends with... | `main` | This PR |
|---|---|---|
| secure input on, first run, or a different holder reported | the note (426 bytes live) | the note |
| secure input on, same holder as the run before | the note again | one line: still on, held by the app, Escape does not stop takeover input, typing does not raise `UserIntervened`, input is still delivered (183 bytes live) |
| secure input off | nothing | nothing |
| the screen locked | the lock note only | the lock note only |

The line stands on its own, so a model whose context lost the full note (compaction, tool-output pruning, `/clear`, a resumed session, a rewind) still reads what holds. The only state is the last full note the session's computer prelude sent, which decides full or short; `capabilities()`, input delivery and `globalEscape` are untouched.

## Why

Secure input holds for as long as a login step takes, and every run in it repeated the full note. In a month of my sessions one checkout carried it on about 17 consecutive results. The model needs the full explanation once, when it might start relying on an Escape stop the user cannot give, and the fact that it still holds on every run after.

This changes one line of #18982's body, which shipped the note with every call "like the lock note"; its review threads did not discuss it, but it is the decision to look at here: the full note on a change, one line in between. The lock and sleep notes still come in full with every run and are not part of this change.

Rejected: sending nothing between changes. That needs a record of what the model still has in context, and pruning, `/clear` and resume each drop the note without anything the tool can see.

## Testing

The real prelude, worker and macOS natives on macOS 26 (`computer` runs that only read `capabilities()`), with a hidden-answer `display dialog` holding secure input for 6 runs and then closed:

| | `main` | This PR |
|---|---|---|
| Bytes of notes, 6 runs with secure input on | 2,556 (426 per run) | 1,341 (426, then 183 per run) |
| Runs after it ended | nothing | nothing |

On the fake native session in `test/tools/computer.test.ts`, 17 runs with one holder carry 7,140 bytes of notes on `main` and 3,252 here (50 runs: 21,000 against 9,093).

`scopes a display-sleep notice to the session's display, and names the app holding secure input unless locked, in full once per holder` now also checks a second run with the same holder (one line naming the holder and what secure input stops), a new holder (the full note) and secure input coming back on after it ended (the full note). With the change to `computer.ts` reverted it fails on the second run; the file passes 156 of 156 on the branch.

```sh
bun test packages/coding-agent/test/tools/computer.test.ts -t "secure input"
```

Not run: a model eval of agents reading the one line instead of the full note. The line carries the same three facts as the note's bullets.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
