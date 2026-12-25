## What


I made `tab.waitForText` find text inside web components, because it was timing out on text that is plainly on the page.

On Chromium and cmux, `tab.waitForText("…")` timed out on text that was plainly on the page when the page drew it inside a web component. It now finds that text.

| 10 waits per page shape, on Chromium and again through cmux's code | `main` | this PR |
|---|---|---|
| Text inside a component (13 shapes) | 0/260 | 260/260 |
| Text the page does not show (23 shapes) | 0/460 | 0/460 |

**Cost:** a wait whose text `main` already finds does the same work as before. Each poll that misses adds one read: about 3.5 ms on an 80,000-element page (`main`'s own read is about 13 ms), 0.7 ms on 8,000, and about 3 ms for a page of 2,000 components.

**Limits:** a wait can still time out, as on `main`, but it should not succeed on text the page does not show. It finds text only when one element inside the component shows all of it with no slot or other component in that element. So these still time out: a sentence split between a component and its surroundings, text that is not inside an element of its own, SVG text, and `exact` on a component's text.

## Why

A component keeps its content in a shadow root. The wait reads `innerText`, which leaves shadow roots out, so an agent that sees "Payment successful" on the page waits for it and loses the whole timeout.

- **The browser decides what the text is.** On a miss, the wait also tests the `innerText` of elements inside each open shadow root, nested ones included. It never joins text itself.
- **An element with a slot or another component inside is not read whole.** `innerText` skips what those show, so "Payment not successful" would read as "Payment successful". The wait goes down to the largest elements that hold neither. A closed root on a plain `div` cannot be detected by any page script, so that gap stays, as in `main`'s own read.

Not changed: WebKit and Tern, where the engine already finds these strings. A `RegExp` behaves as on `main` everywhere: a pattern needs the page's text in reading order, which this read does not have. `tab.text()` and `extract()` also leave shadow roots out, but they return page content, so that is a separate decision.

## Testing

- Ran every shape through `tab.waitForText` on headless Chromium, and through cmux's tab class with its page script answered by the same Chromium, on `main` and on this branch (table above).
- `bun test packages/coding-agent/test/tools/browser-queries.test.ts`: the new test waits for text two components deep on both paths, and checks that "Payment successful" is not found where a slot shows "not" in the middle. With the source change reverted it fails with `tab.waitForText("ARRIVES FRIDAY") timed out`.
- `bun run check` passes on Bun 1.5.0.
- Not run: a live cmux surface.

Review first: `shadowTexts` in `packages/coding-agent/src/tools/browser/queries.ts`, mainly which elements it refuses to read whole.

<details><summary>Reproduce, and the shapes behind the table</summary>

Open a page with this body in a Chromium tab, then run the wait:

```html
<x-a></x-a>
<script>
document.querySelector("x-a").attachShadow({ mode: "open" }).innerHTML = "<p>Payment successful</p>";
</script>
```

```js
await tab.waitForText("Payment successful", { timeout: 1500 }); // main: times out; this PR: resolves
```

Found: one component, one nested in another, text arriving after 500 ms, text unhidden after 100 ms, a wait scoped to the component, an element beside a slot, two blocks in one element, uppercased text as shown, preformatted text (two ways), an element in a `display: contents` wrapper, an element as a slot's default, and a form whose inputs are named like DOM properties.

Not found: "not" shown in the middle by a slot, a slot's default, or a component (a custom element, a plain `div`, or a custom element whose root is closed); text hidden by `hidden`, `visibility`, a closed `<details>` or `content-visibility`, the last two also with a slot inside; a component inside a hidden element or closed `<details>`; light text with no slot; a replaced slot default; style and script text; uppercased or preformatted text in a form the page does not show; hidden light text beside a component; another element's text; and two pages with a clashing `assignedNodes`.

</details>

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
