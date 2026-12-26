## What

I changed macOS `find()` to ask the app for an element's actions only when it returns that element, so searching a window with a long list spends about a third less time on rows nobody asked about.

In Activity Monitor, one `find()` with no matches, over the 5,000 elements it may read, went from 123 and 129 s to 78 and 81 s.

| | `main` | this PR |
|---|---|---|
| Activity Monitor, `find()` with no matches in omp, two runs each | 123.0, 129.3 s | 80.6, 78.3 s |
| Contacts, about 470 people, replay of `find()`'s requests, two runs each | 61.8, 82.6 s | 42.2, 48.2 s |
| Requests to Contacts per `find()`, same replay | about 4,540 | 2,418 |
| Elements lost in Contacts, replay of `ax()`'s 800 | 89 to 105 | 0 |

**Also in `ax()` and `axDelta()`:** they still read every element's actions, but after its children instead of before. The last row is why. Asked for its actions, a group in a Contacts row often replaces its only child, an unnamed element, before the read gets to it. `main` then skips that element and counts it as unreadable at the end of `ax()`.

## Why

In one Contacts session, a `computer` cell with one `find()` and 14 field reads took 80 s, and one with two `find()` calls took 105 s. Neither slept or clicked.

`find()` sent two requests for every element in the window: its attributes, then its actions. Contacts builds an off-screen row again for each request, at about 10 ms. Only the matches need their actions, so `find()` now reads those at the end.

The search that finds a rebuilt row again after a stale ref never needed actions, so it skips them too. It compares whole rows, so `ax()` has to see the same elements it does, which is what the new order gives. In the replay, `main` found 23 to 28 of 34 to 36 Contacts rows again, and this order found 34 of 34.

- **Not parallel requests:** 2, 4 or 8 at once were no faster. The app answers on its main thread.
- **Not skipping off-screen rows:** it would save far more, but `find()` could miss a contact that is in the list. `find()` stays slow there.

**New failure:** when an element's actions can't be read, omp now checks that the app still answers, and fails with a timeout if it doesn't. `main` noticed at the next element, or not at all on the last one.

## Testing

- **In omp:** release addons of `main` and this branch, alternating on the same windows on macOS 26.1. `ax()` text and refs matched in Activity Monitor, Messages and TextEdit, except for TextEdit lines whose text was changing between any two reads. `find()` returned the same matches, bounds and actions in Messages (13) and TextEdit (23); Activity Monitor had none for that search.
- **Contacts is a replay:** its window was hidden, which omp doesn't read, so a small program sent the same requests in the same order. The Mac was busy; the times vary with load.
- `desktop::ax` and `desktop::macos::ax` unit tests: 234 passed on macOS 26.1. `cargo test -p omp-natives --lib desktop::ax`: 58 passed on Linux. The new tests fail if actions are read before children, or if `find()` or `axDelta()` drops them.
- Not run: the other `desktop::` tests on macOS, some of which use the real desktop.

Review `walk_raw_with` and `query` in `desktop/ax.rs` first, then `read_actions` in `desktop/macos/ax.rs`.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
