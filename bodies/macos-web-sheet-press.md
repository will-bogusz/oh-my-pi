## What

I made macOS refuse a press on a web page's control while its window shows a sheet, because in a native app's web view the button still acted behind a sheet nobody could get past.

On macOS, `press()` and a background `el.click()` on a web page's control outside Chromium-based apps now refuse with nothing sent while the control's window shows a sheet, the same refusal a native control in that window already gets. On a WKWebView page with a native sheet up: acted and reported success 10/10 → refused 10/10.

## Why

#19258 refuses an action on a control whose window shows a sheet, but it exempted all web content from that rule along with the hit-test, because Chromium answers hit-tests from a cache that lags the page. The sheet rule reads no hit-test: it reads the window's `AXSheet` child and which window-server window draws the control. So the exemption now covers only the hit-test for web content, and the sheet rule for Chromium-based apps, where I could not measure a press behind a sheet (below). `process::is_chromium` decides that, as it already does for the hit-test.

Non-goals: Chromium-based apps keep `main`'s behaviour; the web hit-test exemption is unchanged; a page's own modal `<dialog>` is not a sheet (it is a group inside the web area in WebKit and Electron alike) and is not touched here.

## Testing

On this Mac (macOS 26), a fixture app with accessory activation policy kept its window behind every other app's: a WKWebView page with a button that counts its clicks and a native sheet (`beginSheet`); `main` refused the window's own native button with the sheet up. Presses went through the natives addon, accessibility only; the front app stayed the same throughout. n = 10 per cell, alternating sheet up and down.

| WKWebView page button | `main` | This branch |
|---|---|---|
| Sheet up | acted, success 10/10 | refused 10/10, nothing acted |
| Sheet down | acted 10/10 | acted 10/10 |
| Pressed as soon as the app ended the sheet, ref read while it was up | acted 10/10 | acted 10/10 |
| The sheet's own button, sheet up (n = 1) | acted | acted |

An Electron 45 fixture, also kept behind (`dialog.showMessageBox(win)`, listed as an `AXSheet`): its page buttons offer no `AXPress`, so `press()` is refused as unsupported with the sheet up, down or just dismissed (10/10 each on this branch, 20/20 on `main`), and the sheet's own button is pressed on this branch.

`cargo test -p omp-natives --lib -- placement`: 11 pass. `web_content_passes_the_hit_test_but_not_a_sheet_outside_chromium` runs the shared gate (`require_shown`) on a fake tree: a hidden page control with no sheet (passes, as before), with a sheet (refused), the sheet's own button (passes), and the same tree in a Chromium app (passes). It fails with the gate reverted to `main`'s, and with the Chromium exemption removed. Clippy and rustfmt pass on macOS and Linux.

Not run: Chrome itself (launching it here could activate it) and Safari. A background `el.click()` goes through the same gate, which the unit test covers; I did not run a live background click. `bun check` was not run: the diff has no TypeScript.

---
- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
