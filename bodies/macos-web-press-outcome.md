## What

I asked an agent to click around Discord and its presses kept coming back as successful while nothing happened, so I made omp click the control when Chromium would drop the press.

An Opus 5.6 task in an Electron window (open a team, then a channel, read its topic) went from 5 eval cells to 3.

On macOS, in a background window:

| Call | `main` | this PR |
|---|---|---|
| `press()` in an Electron 35 to 44 page | reports success, page gets nothing | clicks the control |
| `click()` on a control scrolled out of view in an Electron or Chrome page | reports success, clicks whatever is drawn at the edge of the view, or nothing | scrolls to the control, then clicks it |

> **Chromium context.** Chromium serves its page to accessibility clients in two modes. Reading the app, as omp does, switches on a light one; the full screen-reader mode costs the app work until it quits, so omp avoids it. In the light mode a page leaves out each control's default action. Since Electron 35 a press needs that action, yet up to Electron 44 the control still offers `AXPress` and answers it with success.

- `drops_press` recognizes those presses: Electron 35 or later, web content, and an empty `AXLanguage`, which the page leaves out in the same mode. `Worker` then sends the element's own `click()`, `menu` path included. It refuses where another control's menu lies over the element.
- `cut_to_a_line` recognizes a control that may be scrolled out: Chromium clips its frame to a line on the edge of the view, which counted as inside the view, so the existing scroll was skipped. A control that is still a line after the scroll is clicked where it is only if it is really that thin.

Not changed: presses that already worked, in screen-reader mode, in Electron before 35 and in native apps. Electron 45 and current Chrome no longer offer the press in the light mode, so there `press()` still throws, naming `click()`.

**Not recognized:** apps that embed Chromium 133 to 153 without Electron. By Chromium's source they drop the press too, and `press()` still reports success there.

## Why

`press()` is the call the computer guide recommends first, and a false success sends the agent looking elsewhere. The click was worse: with a button hidden below a panel, `main` toggled the checkbox drawn at the panel's edge.

Rejected: setting `AXManualAccessibility`, which makes the press work but leaves the app in screen-reader mode until it quits; and refusing the press, which costs a turn to reach the same click.

If a later Chromium sends the language without the default action, presses are dropped again; `AXLanguage` on any control shows the mode.

## Testing

Windows behind other apps, counting the clicks each page logged:

| Call | `main` | this PR |
|---|---|---|
| Press, Electron 44, 5 controls including one in a frame | 0/20 | 20/20 |
| Press, Electron 36, same controls | 0/20 | 20/20 |
| Press, control scrolled out of view, Electron 44 | 0/10 | 10/10 |
| Click, control scrolled out of the page or a panel, Electron 44 | 0/37 | 37/37 |
| Click, control scrolled out of a covered Chrome 159 page | 0/10 | 9/10, 1 threw with nothing clicked |
| Click, 1 px button and hidden switch inputs in view, Electron 44 | 9/9 | 9/9 |
| Press, Electron 44 in screen-reader mode | 30/30 | 30/30 |
| Press, Electron 34 | 20/20 | 20/20 |
| Press, native AppKit button | 60/60 | 60/60 |

The task above, 5 Opus 5.6 runs per side at medium effort, no keyboard allowed; every run on both sides gave the right answer:

| Median (range) | `main` | this PR |
|---|---|---|
| Eval cells | 5 (4-5) | 3 (3-4) |
| Total tokens, cached included | 257k (218k-268k) | 170k (163k-215k) |

Presses that already worked keep their time: medians of 512 to 514 ms on `main` and 512 ms here in Electron, and 617 to 619 ms on both for an AppKit button.

`a_press_the_app_would_drop_is_sent_as_the_elements_click` and `a_line_chromium_leaves_on_the_views_edge_is_scrolled_before_the_click` fail with their fix reverted (`cargo nextest run -p omp-natives -E 'test(a_press_the_app) | test(a_line_chromium)'`). Review first: `drops_press` in `macos/ax/enablement.rs`.

---

- [ ] `bun check` passes
- [x] Tested locally
- [ ] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
