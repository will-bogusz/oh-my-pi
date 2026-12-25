## What

I had a month of my agents' browser sessions mined, and they kept guessing at what `tab.screenshot()` returns, so this writes it into the browser guide.

`main` has since documented `request(id)`, so only the screenshot half is left. `tab.screenshot({ path })` has worked on Chromium, WebKit, Tern and cmux since `adbb616f49`, while `docs/tools/browser.md` says screenshot options take no output path and neither prompt lists it or says what the call returns. All three now do.

## Why

An agent that needs the capture in a named file copies it out of the temporary directory or rebuilds saving with raw Puppeteer.

## Testing

- On `main`, `tab.screenshot({ path: "out/a.png" })` returned the absolute path and the file was there, on omp's WebKit and on headless Chromium. Tern and cmux: read in the code, not run.
- Measured on v19.4.3 with an earlier version of this wording, saving a screenshot to a named file: GPT-6.1 Sol went from 0.75 raw `page.screenshot` calls a run to none (8 pairs); Haiku 5.5 copied the file less often but made 0.24 more tool calls a run (17 pairs).

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
