## What


I made omp's WebKit browser keep a tab open when its page has arrived but something on it never finishes loading, because one hung image was enough to lose a page that could already be read.

On omp's WebKit browser, `browser.open` now leaves a page open to read when it arrived but never finished loading: readable afterwards in 0/4 → 4/4 stalled page shapes. The open still fails with a timeout, and the error now names the tab and how to reach it.

Each row is a local page whose text is there at once but where one resource never answers:

| never finishes | `main` | this PR |
|---|---|---|
| image | tab closed | tab open, text readable |
| `async` script | tab closed | tab open, text readable |
| stylesheet at the end of the body | tab closed | tab open, text readable |
| iframe | tab closed | tab open, text readable |
| the page itself (server never answers) | tab closed | tab closed |

## Why

One hung image was enough to lose a page that was already on screen: the open failed with `Browser open timed out after 30000ms while opening tab "…"`, and the next call with `Tab "…" is not open`. Chromium tabs are already kept in this case.

`acquireWebKitTab` treated every failed navigation alike and closed the block. The navigation wait now reports whether the document had committed when time ran out. If it had, the open registers the tab before it fails.

Decisions:
- The commit event decides, not the tab's address: the engine names the address before anything arrives, so a server that never answers would otherwise leave a blank tab.
- The navigation gives up to 500 ms of the open's timeout back for that report, as Chromium opens already do. **Cost:** a page that finishes loading only inside that last half second now times out.
- The error trims the page's address as a successful open does, since a redirect may have added a signed query.

`tab.goto` on WebKit and Tern shares the wait. When nothing arrived, its timeout now says "no new page arrived" instead of calling the document usable.

Unchanged: a navigation that fails and an open that is cancelled still close the tab.

Non-goals: tabs in Tern and cmux still close when their open times out, because they navigate inside their own open calls.

Review first: `acquireWebKitTab` in `tab-supervisor.ts`, then `#awaitNavigation` in `tern-tab.ts`.

## Testing

- Two cases in `browser-webkit-open.test.ts` against a fake WebKit host: a page that commits and never loads keeps its tab, and the error leaves the query out; a page that never commits closes it. The first fails with the source change reverted.
- The table comes from a script that opens each page on the real WebKit engine on macOS and then reads its text, on `main` and on this branch. Pages that load at once, after 1.5 s or after 3 s open as before.
- The same through `browser.open` itself, with a redirect to a stalled page and a server that never answers.
- All `browser-webkit-*` and `browser-tern-*` tests pass (172).
- With the pinned Bun 1.5.0, `check:types` passes on the package; `oxlint .` and `oxfmt --check` pass on the repo.

---

- [x] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
