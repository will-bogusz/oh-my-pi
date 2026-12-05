## What

I made a plain `click()` on a WPF button or check box work while its window sits behind another one, as long as nothing covers the spot being clicked, the same way `press()` has worked since #20179.

| background `click()` on a WPF window behind another window | `main` | this PR |
|---|---|---|
| button, point visible | `BackgroundUnavailable`; the default mode reruns it in takeover, bringing the window forward | the button's `Click` runs, the window stays behind |
| check box, point visible | same | it toggles, the window stays behind |
| control under another window | `BackgroundUnavailable`, then the default takeover rerun | unchanged |

Reading order in `win32/ax.rs`: `Win32Ax::invoke_at_point`, then `legacy_window` and `LegacyPress`.

## Why

WPF drops posted clicks, so a background left click on a WPF window goes through UI Automation at the point (`invoke_at_point`). Containment (`ensure_pattern_safe`) refuses that when the window is not in front, because WPF's `Invoke` and `Toggle` bring it forward. #20179 gave `press()` the LegacyIAccessible default action, which leaves the window behind; the click still hit the refusal.

Decisions:
- Where containment refuses, `invoke_at_point` runs `LegacyPress` on the control it found under the point; whatever `LegacyPress::prepare` turns down keeps the refusal. The same controls qualify as for `press()`.
- `legacy_window` takes the clicked point and requires it to land on the window (`shows_at`, the `WindowFromPoint` test the WPF scroll route uses), before the provider reads and again right before the action.
- A covered point stays refused: a point taken from a screenshot of a window that is now covered says nothing about what is under it.

Limits:
- Only unmodified single left clicks; other clicks keep `main`'s routes.
- A click on a disabled control keeps `main`'s `BackgroundUnavailable`, where `press()` reports `InputFailed`.
- The control pressed is the one found under the point when the call starts; as on `main`'s in-front route, only the window is hit-tested again after the provider reads.
- As with `press()`, a check box's `Click` handler does not run, only `Checked`/`Unchecked`. XAML and UWP hosts stay refused.

## Testing

- `legacy_presses_qualify_only_a_wpf_window_without_a_chromium_child` (Windows unit test) adds two overlapping WPF-class windows: the back one qualifies at a point it shows, not at one the front window covers, enabled or disabled.
- `press_acts_on_a_wpf_window_behind_another_and_leaves_it_there` (ignored; live desktop) adds click rows: behind the app's other window, a clicked button and check box act and the window stays behind; once the other window covers them, a click returns `BackgroundUnavailable` and the app sees nothing.
- On a GitHub-hosted `windows-latest` runner ([run](https://github.com/will-bogusz/oh-my-pi/actions/runs/47558680813), attempt 2; attempt 1 failed before any click, at the existing foreground check), the live test and desktop unit tests passed. With the `invoke_at_point` change reverted the live test failed at the first click (`BackgroundUnavailable`); with `legacy_window`'s point check disabled the unit test failed at the covered point. Rerun: `cargo test -p omp-natives --lib -- desktop::win32::ax::tests::press_acts_on_a_wpf_window_behind_another_and_leaves_it_there --exact --ignored`.
- `scripts/rust-check` (clippy, rustfmt) passes on Linux and Windows.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
