## What

I changed the browser on Chromium to stop waiting for a next page once a link turns out to open none, because each time that happened on a page still loading something, the agent lost about 5 seconds.

It takes two things together: a click or script that leads to a download, a `mailto:` or an empty (204) reply, and a page where an image, frame or async script hasn't finished, such as a hung ad. On a page that has finished loading, `main` already answers in a few milliseconds.

| next call, with an image hanging | `main` | this PR |
|---|---|---|
| `tab.press()` | 4.0 s | 0.06 s |
| `tab.frames()`, `tab.cookies()`, `tab.evaluate()`, `tab.text()` | 5.0 s | 0.05 s |

## Why

After a click that navigates, the next call waits for the new page, so it doesn't act on the one being left (#16907). For a download, that wait ended when Chromium reported that the page had stopped loading. A page with something still loading never reports that, so the call waited out its limit.

Chromium does report that the download's navigation was aborted. The wait now ends 50 ms after that, unless another navigation has started.

- **Why 50 ms:** a navigation that replaces another also aborts it, and starts within about 3 ms. Chromium reports that start whoever caused it (the page, a cross-site frame or popup, Back, a typed address), and before a slow `beforeunload` handler delays the request itself.
- **What changes:** if the page goes somewhere else more than 50 ms after the abort, a call made in between answers on the page still shown. That is what `main` does on a page that has finished loading.
- **What it leaves:** on a finished page, `main` can already miss a 204 that the page's own script replaces with a real page, and act on the old one. That is unchanged.

## Testing

- Live in headless Chromium on Linux, `main` against this branch, medians of 18 tries per call: nine links that open no page (downloads, 204s, redirects to both, a form that downloads, `mailto:`), with and without a hung image.
- `press`, `frames`, `cookies` and `evaluate` while a real page replaces the 204, with an image hanging: all 256 tries got the new page on both, each after waiting for it. Calls started on the abort itself and 60 ms later. The page was replaced by a cross-site frame or popup, Back, a typed address or a timer, with and without `tab.route` and a 300 ms `beforeunload`.
- The frame, Back and typed-address cases again with omp attached to a browser it didn't start: 222 of 222 on both with an image hanging, 221 of 222 on both without.
- Two tests. A link to a 204 on a page whose frame is still loading fails with the source reverted. The other guards the wait when a cross-site frame replaces the clicked page.

Not run: a tab in the omp Chrome extension. WebKit and cmux don't use this code.

Review first: `#awaitsRequestedDocument` in `tab-worker.ts`.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
