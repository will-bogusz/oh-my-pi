## What

<!-- Will: confirm own-words -->
My agents kept writing Playwright chains like `button >> nth=0` in the browser tool and got back a raw "not a valid selector" error, so I made the existing Playwright-only check catch them and say what to write instead.

| Selector | `main` (Chromium / Tern, WebKit) | This PR |
|---|---|---|
| `input >> nth=0`, `figure >> nth=0`, `[role=dialog] >> text=Submit`, `p-button >> nth=0` | `SyntaxError: … is not a valid selector.` / `invalid selector: …` | `Playwright-only selector "…" is not supported by the browser tool. Use … CSS, or "xpath/...". Write a chain as one CSS or xpath/ selector; for the Nth match use "xpath/(//button)[N]" (1-based).` |
| `css=button`, `  css=button` | same raw errors | same message |
| `div > button`, `div>button`, `div >>> button`, `[title="a >> b"]`, `div /* >> */ > button`, `button::-p-text(Next >>)`, `text=Save >> Draft` | unchanged | unchanged |

## Why

`assertSupportedSelector` already refuses Playwright-only pseudos (`:has-text(`, `:visible` …) before Chromium, Tern or WebKit tabs query, with a message naming omp's equivalents. `>>` chains and `css=` were not in it, so they reached the page's `querySelector`. In 5 of our own sessions last month an agent hit that raw error with a `>>` chain; the error says the string is invalid but not what omp takes, and the Nth match is what `>> nth=` was after.

- **`>>` only as selector syntax.** Puppeteer's `>>>`/`>>>>` shadow combinators are not chains. CSS strings, comments and `::-p-…(…)` arguments are masked first, and a query-handler selector (`text=…`, `text/…`, `role/…`) is skipped, since Puppeteer reads `text=Save >> Draft` as text and finds the button today. `role/… >> role/…` keeps its own "role/ selectors do not chain" error.
- **The existing pseudo checks are untouched**, including the `p-` prefix exemption they use; only the chain check looks past it, so `p-button >> nth=0` (a custom element) is caught.

Not in this PR: cmux tabs check only that a selector is a string, for these as for `:has-text(`. `text=` and `>>>` work on Chromium but not on Tern/WebKit, a backend parity question.

## Testing

- Live, through `browser` `run` cells (`tab.attr`, `click`, `text`, `count`) on a local fixture page, headless managed Chromium and omp's WebKit engine on macOS, 19 selectors per engine on `main` and the branch: the 7 in the first two rows go from the raw error to the named message on both engines (7 of 7 each, 0 to 13 ms); the other 12 return the same result on both sides, including `xpath/(//button)[2]` resolving to the second button.
- `bun test test/tools/browser-tab-timeouts.test.ts -t "selector guard"` (`packages/coding-agent`): new rows refuse `figure >> nth=0`, `p-button >> nth=0` and `css=button` and pass the literal-`>>` and `>>>` cases through; with the guard reverted the 3 refusal rows fail. With the `browser-tern*` suites, 153 pass.
- `bun check`: lint and format pass; `check:types` reported the same 111 errors (Bun `BodyInit` typing in `packages/ai`) with and without this change on the Linux host.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
