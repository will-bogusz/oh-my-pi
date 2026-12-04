## What

My agents kept calling `tab.frame()` with part of an iframe's URL, getting "found no matching frame" with no hint of what was there, and dropping to raw `page.frames()` or clicking by coordinates, so now a URL part finds the frame and a miss shows the frames that exist.

| `tab.frame(x)` on a page with two iframes | `main` | This PR |
|---|---|---|
| `x` is part of one frame's URL (`"modalcontrol"`), or a `*` glob of it | found no matching frame | that frame |
| `x` is an `<iframe>` selector, or a frame's exact name or URL | that frame | that frame, still ahead of any URL part |
| `x` is part of both frames' URLs | found no matching frame | refused, listing the two frames |
| `x` matches nothing | found no matching frame | refused, listing the page's child frames |

A URL string reads the way `waitForUrl`, `waitForResponse` and `requests({filter})` already read one: with a `*` it is a glob, otherwise a substring (`urlMatcher` in `tools/browser/network.ts`). Only child frames match by part. The exact lookups run first and unchanged, so on Chromium an exact URL can still name the main frame, and on WebKit and Tern a frame path still wins as before.

On WebKit and Tern a cross-origin frame matches on its live URL or its resolved `src`, not the URL cache `tab.frames()` reads, which is keyed by frame position and goes stale when a sibling iframe is removed.

Chromium (`resolveFrame`) and WebKit/Tern (`TernTab.frame`) share `pickFrame` in `tools/browser/frames.ts`.

## Why

`tab.frame(selectorOrNameOrUrl)` reads like it takes a URL, but it compared URLs only for equality, and an iframe's URL usually carries a query string nobody types. In a month of my own sessions that cost 4 failed calls across two tasks, each followed by a detour (a `page.frames()` dump, a direct fetch of the frame's URL, a screenshot and `clickAt`).

Rejected: taking the first frame whose URL contains the string, which with two widgets from one host acts in the wrong one silently.

Non-goal: `tab.frames()` on WebKit and Tern still reports a removed iframe's URL for the sibling that took its position; that is the cache's own fix.

Related: `fix(coding-agent): list the page's frames when tab.frame() finds none` carries the miss listing alone; this PR rebases down to URL-part matching once it merges.

## Testing

A fixture page with two iframes, one same-origin (named `widget`) and one from another port, driven through the browser tool's `run` action on Chromium and on omp's WebKit host, five runs each:

| Call | `main` (Chromium, WebKit) | This PR (Chromium, WebKit) |
|---|---|---|
| `tab.frame("modalcontrol")` (same-origin URL part) | 0/5, 0/5 | 5/5, 5/5 |
| `tab.frame("sws-gateway")` (other-port URL part) | 0/5, 0/5 | 5/5, 5/5 |
| `tab.frame("*localhost*/widget/*")` | 0/5, 0/5 | 5/5, 5/5 |
| `tab.frame("widget")` (exact name; other frame's URL holds it too) | named frame 5/5, 5/5 | named frame 5/5, 5/5 |
| part of both URLs, and no match | bare refusal | refusal listing both frames, 5/5, 5/5 |

On WebKit, after removing the first of two cross-origin iframes, `tab.frame("new-target")` finds the survivor and `"old-target"` is refused (`main` refused both); a frame named `"1"` still beats path `1`.

Headless `omp -p` sessions asked to click a button in the widget whose URL contains `sws-gateway` (3 runs per arm, low thinking; all answered correctly). Haiku reaches for a URL part; Sol writes an `iframe[src*=…]` selector, which works on both:

| Model | `main` | This PR |
|---|---|---|
| Haiku | 5 failed `tab.frame()` calls, 5.7 tool calls per run | 0 failed, 3.3 per run |
| GPT-6.2 Sol | 0 failed, 2.7 per run | 0 failed, 2.7 per run |

`test/tools/browser-nav-frames-dialogs.test.ts` gains "picks a frame by part of its URL, and lists the frames when the part fits several or none" on headless Chromium, including a token in a frame's query that the refusal must not show. With the fix reverted it fails (`tab.frame("localhost") found no matching frame`); the file passes 16 of 16 on the branch.

```sh
bun test packages/coding-agent/test/tools/browser-nav-frames-dialogs.test.ts
```

Not run: a Tern pane; it runs the same `TernTab.frame` as the WebKit host.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)




