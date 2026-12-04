## What

omp's WebKit browser kept refusing my agents' clicks and fills with just "not visible" or "not editable" and no reason, so they had to go find out with screenshots and `evaluate`; I made it say why, the way Chromium already does.

| Page | WebKit on `main` | WebKit with this PR | Chromium (unchanged) |
|---|---|---|---|
| `display:none` button | `not visible (1 match(es))` | `not visible: display:none (1 match(es))` | `last check: display:none` |
| `visibility:hidden` / zero-size button | `not visible` | `not visible: visibility:hidden` / `zero-size` | same reasons |
| cookie banner over a button | `covered by div` | `covered by div.cookie-banner.consent saying "We use cookies to improve this site."` | `covered by <div.cookie-banner.consent> saying "…"` |
| `fill` on a read-only input | `not editable` | `not editable: input#ro[role=textbox] "Locked field" is read-only` | `Cannot fill a read-only element` |
| `fill` on a plain `<div>` | `not editable` | `not editable: div#plain` | fills it |
| `click()` on a handle from `tab.ref("eN")`, covered | `tab.click({"engine":"ref","ref":"e4-74"}) timed out…` | `handle.click() timed out…` | `handle.click() blocked…` |

Only the message changes: what is actionable, and the retry deadline, stay as on `main`.

## Why

In a month of my WebKit/Tern browser sessions, 16 refusals came back with no reason, each followed by screenshots, `clickAt` retries or an `evaluate` click to learn what the page check already knew.

There are two paths. On a Tern without native DOM reads, the page kit's `target()` already computed the reason and `targetTimeout` dropped it for hidden and not-editable; it now prints it, and the kit adds the cover's text and says read-only only when that is what refuses typing. On native DOM reads (omp's WebKit engine, and Tern builds that answer `dom`), the engine's `resolve` reply has the state but no reason, so once the action gives up `TernTab.#refusalDetail` reads it: the kit's computed style for a hidden element, a native `query` with attributes and text to name a field or a cover. Read-only comes from the refusing reply. That read runs only while the cell has a second of budget left past the action, stops after it, and changes nothing on the page; when it fails or cannot run, the message is `main`'s.

Rejected: reading the reason on every retry (more reads for actions that succeed after a moment's cover), and a reason field in `resolve` (the engine's protocol lives outside this repo). A handle from `tab.id(n)` or `tab.ref("eN")` that is hidden gets no CSS reason, since naming it to the kit takes a mark on the page. Handle calls use Chromium's `handle.<method>()` label, and `press` names the press rather than its focus step.

Non-goals: WebKit still clicks an `opacity:0` element that Chromium refuses, and Chromium's "nearby dialog says" text for a text-less backdrop is not carried over.

Review first: `#refusalDetail` and its call in `#resolveTarget` (`tern/tern-tab.ts`), then `editRefusal`, `describeCover` (`tern/page-kit.ts`) and `describeDomNode` (`tern/dom.ts`).

## Testing

- Live on omp's WebKit engine (headless, macOS) against a local page with one element per refusal kind, 8 s action budget, 3 runs per side: the 10 refusals gave `main`'s and this branch's messages from the table, 30 of 30 on each side. Chromium ran on the same page for its column. The extra read stayed in the noise: from the action's end to the error took a median of 7.5 ms on `main` and 2 ms here (64 and 28 ms at most).
- `bun test packages/coding-agent/test/tools/browser-tern-dom.test.ts`: the cover, CSS-reason, handle `press` and handle `fill` cases fail on `main` (4 of 4) and pass here; a detail read that never answers leaves `main`'s message. `browser-interactions.test.ts`'s Tern kit aim check now expects the cover's text.
- Not run: the Windows and Linux WebKit engines (same TypeScript over the same `dom` replies).

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
