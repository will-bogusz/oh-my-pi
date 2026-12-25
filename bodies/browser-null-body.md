## What


I made reading a whole page wait for it to arrive, because a read right after a click could answer `null`.

Reading a page right after a click that opens it now returns the page. On `main` the read came back `null` 160 of 160 times on Chromium when the page's `<body>` arrived 100 to 1,500 ms after its `<head>`; with this change it does so 0 of 160 times.

| read right after the click, 20 runs at each of 100, 300, 700 and 1,500 ms | `main` | this PR |
|---|---|---|
| `tab.text()`, `tab.html()` on Chromium | 160/160 `null` | 0/160 |
| `tab.text()`, `tab.html()` on WebKit | 82/160 `null` | 0/160 |
| `tab.extract()` on Chromium | 80/80 "found no readable content" | 0/80 |
| `tab.extract()` on WebKit | 42/80 a `TypeError` | 0/80 |

Frames on Chromium have the same fault: `text()` and `html()`, read 250 ms after the frame was pointed at a document whose body took 700 ms, failed 40 of 40 times on `main` and 0 of 40 here.

These reads now look again until the document has a `<body>` or has finished parsing without one, for at most the 20 s that quick page reads get. There is no new option.

## Why

A new document has no `<body>` until the parser reaches it, and these reads looked once. A model that gets `null` either fails on the next string call or takes the page for empty: in our own sessions this failed 4 cells in 3 sessions.

- **Only the wait for a body.** A page that has one is read once, as on `main`, even while it is still filling in.
- **Pages that never have a `<body>`** (an SVG, a frameset on Chromium, a page whose script removed it) still answer `null` to `text()` and `html()`, and `extract()` still fails with "found no readable content".
- **A `<head>` that never finishes** now ends in the read's own timeout error, at most 20 s, where `main` said `null` at once.
- **On WebKit and Tern**, a whole-page `text()` or `html()` that gets no answer now stops at 20 s like the other quick reads, where `main` let it use the rest of the cell.
- **Not covered:** WebKit and Tern frames still answer an empty string this early, because WebKit never answers a script sent to a frame in that state. cmux is unchanged.

Related: #19633 makes reads wait for what an action started, for up to 3 s. A body that comes later than that still reads as `null` there.

Review first: `readBody` in `navigation.ts`, then `#readBody` in `tern-tab.ts`, the same loop for WebKit and Tern. Both accept a `null` only from a document that ended without a `<body>`, because a navigation can land between any two calls.

## Testing

- `bun test packages/coding-agent/test/tools/browser-read-after-navigation.test.ts packages/coding-agent/test/tools/browser-tern-tab.test.ts`. The server holds the page back until the reads have looked at it, so nothing depends on timing. Copied onto `main`, the page, frame and Tern tests fail. A fourth replaces the page in the middle of a read; `main` passes it, and a version that checked for the `<body>` once and then read did not.
- Reads in a tight loop while 25 pages load: `text()` and `html()` returned `null` 8,084 times on `main` and 0 of 11,296 here on Chromium; 25,959 times and 0 of 48,583 on WebKit.
- An image, XML, an SVG, a frameset and a page without its body, read once loaded: same answers as `main` on both engines.
- Not run: Tern itself. It shares its driver with WebKit, which was.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
