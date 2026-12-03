## What

`tab.extract({format: "text"})` took the whole options object as the format and failed with "produced empty [object Object] content", so I made extract read an options object passed alone the way `ariaSnapshot` already does, and refuse any format other than `markdown` or `text` by naming the two.

| Call | `main` | this PR |
|---|---|---|
| `extract({format: "text"})` | `produced empty [object Object] content` | the page's text |
| Python `extract(format="text")` | `produced empty [object Object] content` | the page's text |
| `extract({selector: "#scope", outline: true})` | `produced empty [object Object] content` | the heading outline |
| `extract("outline")` | `produced empty outline content` | `format must be "markdown" or "text", got "outline"` plus the signature |

## Why

Each backend took the first argument as the format with `formatArg ?? "markdown"` and no check, so an object or a guessed word like `"outline"` ran the whole extraction and failed with an error that names neither mistake. Python keyword arguments arrive as exactly that object: `tab.extract(format="text")` sends `[{format: "text"}]`. In a 23-session benchmark of Haiku driving a sign-in flow, 8 extract calls across 7 sessions were options-first or used a guessed format.

`extractArgs` in `tab-arguments.ts`, next to `optionalSelectorArgs`, makes the one decision: a plain object passed alone is the options and its `format` names the format; otherwise the first argument is the format, with `null` or nothing meaning Markdown as before. The tab worker (Chromium), Tern's tab (WebKit and the Tern pane) and cmux each call it, and the tool prompt and `docs/tools/browser.md` list the two formats. No new format is added; `outline` stays an option.

## Testing

- `browser-snapshot-plus.test.ts`: two rows in the extract test, an options-only call with `format`, `selector` and `filter` returning the scoped section as exact plain text, and `extract("outline")` refused naming the formats. With the fix reverted, the test fails.
- Live on macOS, omp's own headless Chromium and WebKit against a locally served page, 5 runs per call per engine: each JavaScript row of the table went from failing 5 of 5 on `main` to the result shown, 5 of 5. The Python row ran once per side on Chromium through a real kernel. `extract(null, {format: "text"})` still returns Markdown, as on `main`.
- Linux: `browser-readable`, `browser-snapshot-plus` and `browser-prelude-facade` tests pass (56); `check:types` reports no error that `main` does not also report on that host.
- Not run: a Tern pane and cmux live. Both make the same `extractArgs` call before reading the page; WebKit runs through Tern's tab code.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
