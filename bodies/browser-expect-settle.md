## What

I made `tab.expect()` wait for the step before it, so checking a click that worked no longer comes back `false`.

A Save button answers after 800 ms. `tab.act("click the Save button")`, then `tab.expect("the page says the address is saved")`: `false` 5 of 5 times on main, `true` 5 of 5 here, with the real tool and judge (branch at `4e99329599e`). Asked again 1.5 s later, main says `true`.

| `tab.act()` or a click, then `tab.expect()` at once (20 runs each, median, judge stubbed) | main (`af39403e89f`) | this PR |
|---|---|---|
| save answers after 300 ms | shown the old page 20/20, 85 ms | 0/20, 559 ms |
| 800 ms | 20/20, 87 ms | 0/20, 1,032 ms |
| 2000 ms | 20/20, 87 ms | 0/20, 2,245 ms |
| the click changes the page at once | 85 ms | 230 ms |
| the request never answers | 86 ms | 3,100 ms |
| text on the page keeps changing | 86 ms | 3,091 ms |
| no action since the last look | 74 ms | 80 ms |

## Why

The browser prompt tells the model to loop `tab.act(intent)` over known steps in one cell and check with `tab.expect(condition)` instead of an observe per step. `act()` was safe there: it starts from `ariaSnapshot()`, which since #19045 waits for what the last action started. `expect()` reads the URL, title and a screenshot, and none of those wait, so it judged the page before the step had landed.

`expect()` now asks the tab for that same wait before its first read: the action's requests, then 150 ms without DOM changes, 3 s at most. `runInTab` carries it as an internal `settle` flag. No other helper gains a wait, and Tern and cmux tabs are unchanged.

What the click opens can now arrive during `expect()`, so `expect()` prints it to the cell as `observe()` does: a dialog's text, or where a PDF was saved. A `confirm` that opens late makes `expect()` throw and name the dialog, also as `observe()` does; main judged the old page.

As with `observe()`, the first `expect()` after `browser.open` or `goto` also waits for the page load's requests. A request slower than 3 s, or a change that starts more than 150 ms after the click without a request, is still judged early.

Supersedes #19633, which made every page read wait.

## Testing

- `bun test packages/coding-agent/test/tools/browser-menus.test.ts`: `tab.expect judges what the click before it brought and reports the dialog it opened` checks the URL, title and a screenshot pixel the judge receives, and the dialog text the cell prints. With the fix reverted, the judge gets all three from the page before the click.
- The browser test files pass (1,357 passed, 8 skipped on Linux).

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
