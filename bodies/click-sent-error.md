## What

I changed the error a browser click gives when the page it opened is slow to answer, because it read as if nothing had happened, and agents clicked again and placed the same order twice.

The test: an agent places one order in a shop whose confirmation page takes 14 s, and the shop counts the orders.

| runs with more than one order | `main` | this PR |
|---|---|---|
| Claude Haiku 5.5, "place the order and tell me the order number" | 5 of 8 | 0 of 8 |
| Claude Haiku 5.5, told to click with `tab.id(n).click()` | 7 of 8 | 2 of 8 |
| GPT-6.2 Sol (low), "place the order and tell me the order number" | 0 of 6 | 0 of 6 |
| GPT-6.2 Sol (low), told to click with `tab.id(n).click()` | 3 of 6 | 0 of 6 |

The text, for a click whose page has not answered after 8 s:

- **`main`:** `handle.click() timed out after 8000ms`
- **This PR:** `handle.click() timed out after 8000ms: the click was sent, and the page it opened had not answered after 8 s, so omp cancelled that load. The click may already have taken effect (an order placed, a form sent): check before clicking again`

`tab.click()` leaves the page loading, and its error says that instead.

## Why

After a click, omp reads from the page to confirm that the element got it. Chromium holds that read until the next page's server answers, so with a slow server a click that worked still times out.

Only the text changes. omp uses the new text when the page asked to go somewhere else after the mouse button came up. A disabled button on a page that was already leaving keeps the old text.

- **The cancelled load is not fixed here.** Related: #23283, which reports that `tab.id(n).click()` stops the slow page.
- **What it costs:** because that page is still cancelled, the agent often stops without an order number and says the order may exist. Haiku gave a real number in 3 of 16 runs, one of them after a second order, against 9 of 16 on `main`, 6 of them after a second order. Sol never got a number on either, and here always said it couldn't tell whether the order went through.
- **On a page that is safe to open twice,** a slow report, Haiku gave the right figure in 20 of 24 runs here and 22 of 24 on `main`, and took 7 to 10 s longer at the median (22 of the 24 pairs were timed).
- **What is left:** in both remaining double orders Haiku requested the order address with `curl` to check on it.

## Testing

- The agent runs used `omp -p` on Linux, `main` and this branch in turn, with the wording fixed before the first run.
- 46 scripted cases in headless Chrome 159 on Linux: slow links, buttons, forms and frames, pages that never answer, a second click or key press after the timeout, a stuck page and a disabled button. Clicks, orders, page addresses and later calls were the same on `main` and this branch, and times were within 0.1 s.
- Two tests in `browser-read-after-navigation.test.ts`: the text for a click by selector and by element, and the old text for the disabled button. The first fails with the source reverted; the second guards the text `main` already gives.
- The 38 browser test files that click or import the changed code pass. `bun run check` passes (it skips the Rust half for a TypeScript change).

<details><summary>Repro, one JavaScript Eval cell</summary>

```js
let orders = 0;
const shop = Bun.serve({ port: 0, idleTimeout: 0, async fetch(req) {
  const html = { headers: { "content-type": "text/html" } };
  if (new URL(req.url).pathname !== "/order") return new Response(`<button onclick="location.href='/order'">Place order</button>`, html);
  orders++;
  await Bun.sleep(14000);
  return new Response(`<h1>Order placed</h1>`, html);
} });
const tab = await browser.open({ name: "shop", app: "chromium", url: `http://127.0.0.1:${shop.port}/` });
const [button] = (await tab.observe()).elements;
const message = await tab.id(button.id).click().catch(error => error.message);
print(message, "| orders:", orders);
```

`main` prints `handle.click() timed out after 8000ms | orders: 1`.
</details>

Not run: a tab in the omp Chrome extension, and Windows. WebKit tabs don't make this read.

Review first: `beforeRelease` in `clickElement` (`interactions.ts`).

---

- [x] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
