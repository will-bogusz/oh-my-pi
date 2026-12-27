## What


I made `tab.waitForText` find text inside web components, because it was timing out on text that is plainly on the page.

This is about string waits on Chromium and cmux, for text the page draws inside a web component.

| 10 waits per page shape | Chromium, `main` → this PR | cmux code on a WKWebView, `main` → this PR |
|---|---|---|
| Text inside a component (15 shapes) | 0/150 → 150/150 | 0/150 → 150/150 |
| Text that should not match (24 shapes) | 0/240 → 0/240 | 0/240 → 0/240 |

**Cost:** a wait whose text `main` already finds does the same work as before. In Chromium, a poll that misses takes about 8.6 → 11.5 ms on an 80,000-element page, 0.7 → 1.2 ms on 8,000 elements, 0.2 → 4 ms with 2,000 components, and 0.2 → 7 ms with one component holding 8,000 inline elements.

**Limits:** the new read finds a string only when one element inside the component shows all of it, with no slot or other component in that element. The common miss is a component's label inside another component, such as `<x-button>Save changes</x-button>`, or a label beside an icon component. `exact`, a `RegExp`, SVG text, and a sentence that crosses a component's edge also still time out, as on `main`.

## Why

A component keeps its content in a shadow root. The wait reads `innerText`, which leaves shadow roots out, so an agent waiting for "Payment successful" loses the whole timeout.

- **The browser decides what the text is.** When the page's own text misses, the same check tests the `innerText` of elements inside each open shadow root, nested ones included. It never joins text itself.
- **An element with a slot or another component inside is not read whole.** `innerText` skips what those show, so "Payment not successful" would read as "Payment successful". The wait goes down to the largest elements that hold neither.
- **A `RegExp` does not search components.** A pattern for "no loading message" would pass on any piece of the page without one.
- **It is still one check per poll**, so cmux's timeout still covers it.

What counts as shown is what `main` counts outside components: `opacity: 0`, clipped text and (in Chromium) an unselected `<option>` match, and a "not" from `::before` or a closed root on a plain element is missed. The table leaves out one shape that matches before and after: page text around a component that shows "not".

Not changed: omp's own WebKit engine and Tern, which find strings themselves, and `tab.text()` and `extract()`, which also leave shadow roots out.

## Testing

- Ran every shape on `main` and on this branch, through `tab.waitForText` on headless Chromium and through cmux's tab class on an offscreen WKWebView, in the page's own world as in cmux.
- `bun test packages/coding-agent/test/tools/browser-queries.test.ts`: the new test waits for text two components deep on both paths, and checks that "Payment successful" is not found where a slot shows "not" in the middle. Against `main`'s source it fails with `tab.waitForText("arrives friday") timed out`.
- `bun run check` passes on Bun 1.5.0.
- Not run: the live cmux app.

Review first: `textMatches` in `packages/coding-agent/src/tools/browser/queries.ts`, mainly which elements it refuses to read whole.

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

Found: one component, one nested in another, text arriving after 500 ms, text unhidden after 100 ms, a wait scoped to the component, an element beside a slot, two blocks in one element, uppercased text as shown and in another case, preformatted text (two ways), an element in a `display: contents` wrapper, an element as a slot's default, HTML in an SVG `foreignObject`, and a form whose inputs are named like DOM properties.

Not found: "not" shown in the middle by a slot, a slot's default, or a component (a custom element, a plain `div`, or a custom element whose root is closed); text hidden by `hidden`, `visibility`, a closed `<details>` or `content-visibility`, the last two also with a slot inside; a component inside a hidden element or closed `<details>`; light text with no slot; a replaced slot default (two ways); a tab panel its tabs component does not slot; style and script text; preformatted text with its spaces collapsed; hidden light text beside a component; another element's text; `exact` in another case; and two pages with a clashing `assignedNodes`.

</details>

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
