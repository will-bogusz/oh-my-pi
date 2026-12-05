## What

I made a plain `click()` on a WPF button work while its window sits behind another one, as long as nothing covers the spot being clicked, the same way `press()` has worked since #20179.

| background `click()` on a WPF window behind another window | `main` | this PR |
|---|---|---|
| button, point visible | `BackgroundUnavailable`; the default mode reruns it in takeover, bringing the window forward | the button's `Click` runs, the window stays behind |
| check box, point visible | same | unchanged |
| control under another window | `BackgroundUnavailable`, then the default takeover rerun | unchanged |

## Why

WPF drops posted clicks, so a background left click on a WPF window goes through UI Automation at the point (`invoke_at_point`). Containment (`ensure_pattern_safe`) refuses that when the window is not in front, because WPF's `Invoke` and `Toggle` bring it forward. #20179 gave `press()` the LegacyIAccessible default action, which leaves the window behind; the click still hit the refusal.

Decisions:
- Where containment refuses, `invoke_at_point` runs `LegacyPress` on the control it found under the point; whatever `LegacyPress::prepare` turns down keeps the refusal.
- Only a button qualifies for a click (`legacy_kind`): its default action raises `Click`. A check box's raises `Checked`/`Unchecked` but not `Click`, so the click would report success while the app's click handler never ran; it keeps the refusal and the takeover rerun's real click.
- `legacy_window` requires the clicked point to land on the window (`shows_at`, the WPF scroll route's `WindowFromPoint` test), before the provider reads and again right before the action.
- A covered point stays refused: a point taken from a screenshot of a window that is now covered says nothing about what is under it.

Limits:
- Only unmodified single left clicks; other clicks keep `main`'s routes. A disabled button keeps `main`'s `BackgroundUnavailable`, where `press()` reports `InputFailed`.
- The button pressed is the one found under the point when the call starts; as on `main`'s in-front route, only the window is hit-tested again after the provider reads.

## Testing

- `only_a_button_takes_its_default_action_for_a_click`: a button qualifies for both, a check box for a press only. `legacy_presses_qualify_only_a_wpf_window_without_a_chromium_child` adds two overlapping WPF-class windows: the back one qualifies at a point it shows, not at one the front window covers, enabled or disabled.
- `press_acts_on_a_wpf_window_behind_another_and_leaves_it_there` (ignored; live desktop) adds click rows behind the app's other window: a button runs `Click` once and the window stays behind; a check box, and the button once covered, return `BackgroundUnavailable` and the app sees nothing.
- On a GitHub-hosted `windows-latest` runner ([run](https://github.com/will-bogusz/oh-my-pi/actions/runs/47562110885)), the live test and desktop unit tests passed. With the `invoke_at_point` change reverted the live test failed at the button click; letting a check box qualify failed it at the check box click; with `legacy_window`'s point check disabled the unit test failed. Rerun: `cargo test -p omp-natives --lib -- desktop::win32::ax::tests::press_acts_on_a_wpf_window_behind_another_and_leaves_it_there --exact --ignored`.
- `scripts/rust-check` (clippy, rustfmt) passes on Linux and Windows.

---

- [ ] `bun check` passes
- [x] Tested locally
- [x] CHANGELOG updated with the required attribution (if user-facing; internal issue fixes use issue links, external contributions add the PR link and contributor credit after creation)
