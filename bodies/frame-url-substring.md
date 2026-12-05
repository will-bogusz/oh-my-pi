## What

My agents kept calling `tab.frame()` with part of an iframe's URL and getting refused, so now a URL part finds the frame.

**The decision:** whether `tab.frame()` should accept part of a URL. This PR says yes: a string that is no `<iframe>` selector and no frame's exact name or URL picks the one child frame whose URL contains it, or matches it as a `*` glob, the way `waitForUrl` reads a URL.

| `tab.frame(x)` on a page with two iframes | `main` | This PR |
|---|---|---|
| `x` is part of one frame's URL (`"modalcontrol"`), or a `*` glob of it | refused, listing the frames | that frame |
| `x` is an `<iframe>` selector, or a frame's exact name or URL | that frame | that frame, still ahead of any URL part |
| `x` is part of both frames' URLs | refused, listing the frames | refused as ambiguous, listing the two frames |
| `x` matches nothing | refused, listing the frames | refused, listing the frames |

URL parts go through `urlMatcher` in `tools/browser/network.ts`, which `waitForUrl`, `waitForResponse` and `requests({filter})` already use. Only child frames match by part. The exact lookups run first and unchanged, so on Chromium an exact URL can still name the main frame, and on WebKit and Tern a frame path still wins as before. Chromium (`resolveFrame`) and WebKit/Tern (`TernTab.frame`) share `pickFrame` in `tools/browser/frames.ts`.

On Chromium a CSS selector that finds an element holding no frame, or that finds the root element because the string holds a `*`, now falls through to the name and URL lookups instead of failing. On WebKit and Tern a cross-origin frame matches by its live URL or its `src` resolved against its document, not the URL cache `tab.frames()` reads, which is keyed by frame position and goes stale when a sibling iframe is removed.

## Why

`tab.frame(selectorOrNameOrUrl)` reads like it takes a URL, but it compares URLs only for equality, and an iframe's URL usually carries a query string nobody types. `main` now lists the frames on a miss and names an `iframe[src*=…]` selector, so an agent recovers, but only after the refused call.

Rejected: taking the first frame whose URL contains the string, which with two widgets from one host acts in the wrong one silently.

Non-goal: `tab.frames()` on WebKit and Tern still reports a removed iframe's URL for the sibling that took its position; that is the cache's own fix.

## Testing

A fixture page with two iframes, one same-origin (named `widget`) and one from another port, driven through the browser tool's `run` action on Chromium and on omp's WebKit host:

| Call | `main` (Chromium, WebKit) | This PR (Chromium, WebKit) |
|---|---|---|
| `"modalcontrol"`, `"sws-gateway"` (URL parts), `"*localhost*/widget/*"` | refused | that frame |
| `"widget"` (exact name; the other frame's URL holds it too) | named frame | named frame |
| `"?"` (part of both URLs) | refused | refused as ambiguous, listing both |

Headless sessions (low thinking), asked to fill a form inside the iframe "whose URL contains" `pay-gateway` (cross-origin, unnamed) or `order-summary` (same-origin, named), on WebKit, paired, every answer correct in both arms:

| | `main` | This PR | paired difference (95% bootstrap) |
|---|---|---|---|
| Haiku 5.5, eval cells per run (16 pairs) | 4.8 | 3.5 | -1.3 [-1.8, -0.8], fewer in 12, more in none |
| Haiku 5.5, refused `tab.frame()` calls per run | 1.2 | 0 | -1.2 [-1.4, -1.0] |
| GPT-6.1 Sol, eval cells per run (8 pairs) | 4.3 | 3.6 | -0.6 [-1.3, -0.1] |

`test/tools/browser-nav-frames-dialogs.test.ts` gains "picks a frame by part of its URL, and lists the frames when the part fits several or none" on headless Chromium: URL parts and a glob find the frame, an exact name beats a URL part, a selector finding a frameless element falls through, and the ambiguous and missing cases list the frames without a token from a frame's query. It replaces `main`'s case asserting that a URL part is refused. With the fix reverted it fails.

```sh
bun test packages/coding-agent/test/tools/browser-nav-frames-dialogs.test.ts
```

Not run: a Tern pane; it runs the same `TernTab.frame` as the WebKit host.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
