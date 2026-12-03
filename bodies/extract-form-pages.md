## What

`tab.extract()` on a page with barely any article text, like a sign-in form, threw "found no readable content" even though the page obviously has text on it, so I made its fallback read a fresh parse of the page instead of the document Readability had already emptied.

On a local sign-in page, `tab.extract("text")` and `tab.extract()` fail 5 of 5 times on `main` and return the form's text 5 of 5 times with this PR, on headless Chromium and on WebKit.

| `tab.extract` on a sign-in form | `main` | this PR |
|---|---|---|
| `extract("text")` | `found no readable content on <url>` | `Sign in` / `Email Password Sign in` |
| `extract()` (Markdown) | `found no readable content on <url>` | `# Sign in` / `Email Password Sign in` |

## Why

`extractReadableFromHtml` (`packages/coding-agent/src/tools/browser/readable.ts`) tries Readability first, then a selector chain (`[data-pagefind-body]`, `article`, `main`, ..., `body`). Readability's `parse()` consumes the document it is given (its doc comment says not to reuse it), and when it finds no article it leaves `<body>` empty: on the form above, 237 characters of body become 0. Every fallback candidate was then empty, so the fallback never produced anything after a page Readability rejected.

When Readability returns no article, the chain now reads a fresh parse, minus what Readability itself drops before scoring: `script`, `style`, `noscript`, `template`, and elements hidden by `hidden`, `aria-hidden="true"` or an inline `display: none` / `visibility: hidden`. A form's hidden "wrong password" message or a JSON state script is not returned as page text. When Readability did find an article, or a `selector` skips it, nothing changes. Cloning the document before every Readability run would also work, but it costs a clone on every successful call too.

All backends call this function: the tab worker (Chromium), Tern's tab (WebKit and the Tern pane) and cmux. In a 23-session benchmark of Haiku signing in to a test site, 6 sessions hit this error.

## Testing

- `browser-readable.test.ts`: a new case extracts a sign-in form carrying a hidden error, a `display: none` block and a JSON script, in text and in Markdown, and checks the exact text and the title. Both rows fail on `main` (no result) and pass here: `bun test packages/coding-agent/test/tools/browser-readable.test.ts`.
- Live on macOS, omp's own headless Chromium and WebKit against a locally served sign-in page, 5 runs per call: the table above, 0 of 5 on `main` and 5 of 5 here on both engines.
- Linux: `browser-readable`, `browser-snapshot-plus` and `browser-prelude-facade` tests pass (58); `check:types` reports no error that `main` does not also report on that host.
- Not run: a Tern pane and cmux live. They pass the page's HTML to the same function; WebKit runs through Tern's tab code.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
