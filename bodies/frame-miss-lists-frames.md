## What

My agents kept passing part of an iframe's URL to `tab.frame()` and getting a bare "found no matching frame", so now a miss lists the page's frames and points at the `iframe[src*=…]` selector that already picks one by part of its URL.

| `tab.frame(x)` on a page with two iframes | `main` | This PR |
|---|---|---|
| `x` is an `<iframe>` selector, a frame's exact name or URL, or on WebKit and Tern its frame path | that frame | that frame |
| `x` is part of a URL, or names no frame | `found no matching frame` | refused, naming `iframe[src*="…"]` and listing the page's child frames |
| the page has no child frames | `found no matching frame` | refused, saying the page has no child frames |

Which frame a string finds is unchanged, and so is Chromium's error for a selector that finds an element holding no frame; only the miss's text is new. Each row gives the frame's name and its URL without query, fragment or credentials (they often carry session tokens), at most 8 rows cut to one line each; a `file:` frame shows its home-relative path with control characters dropped. When anything was cut, the refusal points to `tab.frames()` for the full values.

Chromium (`resolveFrame`) and WebKit/Tern (`TernTab.frame`) build the refusal with `noFrameError` in `tools/browser/frames.ts`. On WebKit and Tern a cross-origin row shows the frame's `src` resolved against its document (the page kit now reports it), not the URL cache `tab.frames()` reads, which is keyed by frame position and names a removed sibling's URL for the frame that took its place.

## Why

`tab.frame(selectorOrNameOrUrl)` reads like it takes a URL, but it compares URLs only for equality, and an iframe's URL usually carries a query string nobody types. In two tasks from my own sessions that bare miss sent the agent on a detour: a `page.frames()` dump, a direct fetch of the frame's URL, a screenshot and `clickAt`.

Related: #21661 makes `tab.frame()` itself accept part of a URL; that changes which calls return a frame, so it stays there as its own decision, and this PR carries only the refusal.

## Testing

A fixture page with a same-origin iframe named `widget` and one from another port whose URL carries `?token=…`, driven through the browser tool's `run` action on Chromium and on omp's WebKit host:

| Call | `main` (Chromium, WebKit) | This PR (Chromium, WebKit) |
|---|---|---|
| `tab.frame("widget")` (name), and the other frame's exact URL | that frame | that frame |
| `tab.frame("modalcontrol")`, `"sws-gateway"` (URL parts), `"nowhere"` | `found no matching frame` | refused, listing both frames, no token shown |

Headless `omp -p` sessions (low thinking) asked to fill a form inside the iframe "whose URL contains" `pay-gateway` (cross-origin, unnamed) or `order-summary` (same-origin, named), paired runs on WebKit, every answer correct in both arms:

| | `main` | This PR | paired difference (95% bootstrap) |
|---|---|---|---|
| Haiku 5.5, eval cells per run (32 pairs) | 6.4 | 5.3 | -1.2 [-2.0, -0.3], fewer in 17, more in 8 |
| Haiku 5.5, output tokens per run | 1,732 | 1,366 | -366 [-569, -149] |
| GPT-6.1 Sol, eval cells per run (8 pairs) | 4.3 | 4.3 | 0.0 [-0.6, 0.8] |

Haiku tried the URL part first in both arms; it went on to the `iframe[src*=…]` selector in 27 of 32 runs on this PR and 2 of 32 on `main`.

`test/tools/browser-nav-frames-dialogs.test.ts` gains two cases on headless Chromium: a URL part is still refused and the refusal lists the named, cross-origin and `about:blank#…` frames without their query or fragment, and a `file:` frame is listed by its `~/` path. With the fix reverted both fail on the bare `found no matching frame`.

```sh
bun test packages/coding-agent/test/tools/browser-nav-frames-dialogs.test.ts
```

Not run: a Tern pane; it runs the same `TernTab.frame` as the WebKit host.

---

- [ ] `bun check` passes
- [ ] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
