## What


I made a ref from `ariaSnapshot()` stay with its element, because an older ref could click or type into a different one without any error.

On `main`, an agent that takes a second `tab.ariaSnapshot()` after the page gains a row, then uses a ref from the first one, clicks or types into the wrong element with no error. A ref now names one element until that element leaves the document, or a later snapshot shows it with another role or name; after that it is refused.

> **Refs.** `tab.ariaSnapshot()` prints the page as text with an id on each node, such as `button "Delete" [ref=e8]`. The agent acts on it with `tab.ref("e8").click()` or `tab.click("e8")`.

Twenty controls per case, real clicks and typing, the same counts on headless Chromium and on omp's WebKit engine unless noted:

| Between reading the ref and using it | `main`: wrong element | this PR |
|---|---|---|
| A row is added, then a newer snapshot | 20 of 20 | 20 right |
| Page unchanged, then a snapshot of only that list | 18 of 20, 2 refused | 20 right |
| A row is added by `tab.act()`, then a second `tab.act()` (Chromium) | 20 of 20 | 20 right |
| The first row is removed, then a newer snapshot | 20 of 20 | 19 right, the removed one refused |
| The list is rebuilt with a new first row, then a newer snapshot | 20 of 20 | 20 refused |
| The page moves fields in from an iframe, no newer snapshot | 20 of 20 | 20 right |

`ariaSnapshot({ diff: true })` works again too: on a 2,000-row page, one added row returns 345 characters instead of the whole 291,795, because the other rows' refs no longer change.

## Why

Every snapshot wiped the refs and counted again from `e1`, so one new element shifted every number after it. The prompt said to use the last snapshot's refs, but `tab.act()` takes its own snapshot, so an agent following that rule was still caught.

- **Playwright already does this.** Its snapshot code, which omp bundles, keeps an element's ref while its role and name stay the same. This removes our wipe, keeps the counter on the document so a removed element's number is not reused, and records which document issued a ref, because an element moved in from a frame brings its old number along.
- **Refusing every older ref was the alternative.** It breaks refs that work today on an unchanged page.
- **What stops working:** after a newer snapshot, a ref is refused if its element was replaced by an identical one or renamed. On `main` it landed right only when nothing had moved. A renamed element is refused even as the same node, because pages reuse nodes for other records.
- **Not covered:** a new document counts from `e1` again, as on `main`.

Related: #21703 passes a snapshot id through `tab.act()` for its own refs; this fixes refs the agent holds.

## Testing

A script drove 21 sequences on both engines, on `main` and on this branch. Without a new page loading, wrong actions went from 198 to 0 per engine. Snapshot text is the same length, and snapshots are no slower on Chromium (median of 25 on the 2,000-row page, three runs each: 62 to 70 ms before, 57 to 65 ms after); WebKit timings were too noisy to tell apart.

`bun test packages/coding-agent/test/tools/browser-snapshot-plus.test.ts` covers it; both new tests fail with `main`'s bundle, where text meant for one field lands in another.

<details><summary>Repro, one JavaScript Eval cell</summary>

```js
const tab = await browser.open({ name: "refs", url: "data:text/html,<ul><li><input aria-label=A></li><li><input aria-label=B></li></ul>" });
const ref = (await tab.ariaSnapshot()).match(/"B".*?\[ref=(e\d+)\]/)[1];
await tab.evaluate(() => document.querySelector("ul").prepend(document.querySelector("li").cloneNode(true)));
await tab.ariaSnapshot();
await tab.ref(ref).fill("for B");
await tab.evaluate(() => [...document.querySelectorAll("input")].map(i => i.ariaLabel + "=" + i.value));
```

`main` returns `["A=", "A=for B", "B="]`; this PR returns `["A=", "A=", "B=for B"]`.

</details>

Not run: cmux, which evaluates the same bundle.

Review `scripts/generate-aria-snapshot.ts` first: `aria-snapshot.bundle.txt` is its output, regenerated with the repo's pinned Bun.

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
